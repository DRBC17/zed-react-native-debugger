mod attach;
mod js_debug;
mod metro;

use std::net::Ipv4Addr;
use zed_extension_api::{
    self as zed, serde_json::Value, DebugAdapterBinary, DebugTaskDefinition,
    StartDebuggingRequestArguments, StartDebuggingRequestArgumentsRequest, TcpArgumentsTemplate,
    Worktree,
};

const ADAPTER: &str = "React Native";

struct ReactNativeExtension;

impl zed::Extension for ReactNativeExtension {
    fn new() -> Self {
        Self
    }

    fn dap_request_kind(
        &mut self,
        name: String,
        config: Value,
    ) -> Result<StartDebuggingRequestArgumentsRequest, String> {
        if name != ADAPTER || config["request"] != "attach" {
            return Err("React Native supports request: attach only".into());
        }
        Ok(StartDebuggingRequestArgumentsRequest::Attach)
    }

    fn get_dap_binary(
        &mut self,
        name: String,
        task: DebugTaskDefinition,
        supplied: Option<String>,
        worktree: &Worktree,
    ) -> Result<DebugAdapterBinary, String> {
        if name != ADAPTER {
            return Err(format!("Unknown adapter: {name}"));
        }
        let config: Value = serde_json::from_str(&task.config).map_err(|e| e.to_string())?;
        let origin = attach::metro_origin(&config)?;
        let targets = metro::discover(&origin)?;
        let configuration = attach::configure(&config, &targets, &worktree.root_path())?;
        let server = js_debug::server_path(supplied)?;
        let connection =
            zed::resolve_tcp_template(task.tcp_connection.unwrap_or(TcpArgumentsTemplate {
                host: None,
                port: None,
                timeout: None,
            }))?;
        if Ipv4Addr::from(connection.host) != Ipv4Addr::LOCALHOST {
            return Err("The debug adapter TCP server must bind to 127.0.0.1".into());
        }
        Ok(DebugAdapterBinary {
            command: Some(zed::node_binary_path()?),
            arguments: vec![server, connection.port.to_string(), "127.0.0.1".into()],
            envs: vec![],
            cwd: Some(worktree.root_path()),
            connection: Some(connection),
            request_args: StartDebuggingRequestArguments {
                request: StartDebuggingRequestArgumentsRequest::Attach,
                configuration: configuration.to_string(),
            },
        })
    }
}

zed::register_extension!(ReactNativeExtension);
