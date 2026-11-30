use serde_json::{json, Value};
use url::Url;

pub fn metro_origin(config: &Value) -> Result<Url, String> {
    let input = config
        .get("metroUrl")
        .map_or(Ok("http://localhost:8081"), |v| {
            v.as_str().ok_or("metroUrl must be a string")
        })?;
    let url = Url::parse(input).map_err(|e| format!("Invalid metroUrl: {e}"))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("metroUrl must be an HTTP(S) origin without credentials, path or query".into());
    }
    Ok(url)
}

pub fn configure(config: &Value, discovery: &Value, root: &str) -> Result<Value, String> {
    let object = config
        .as_object()
        .ok_or("Configuration must be an object")?;
    for key in object.keys() {
        if !["request", "metroUrl", "projectRoot", "targetId", "trace"].contains(&key.as_str()) {
            return Err(format!("Unsupported React Native option: {key}"));
        }
    }
    if config["request"] != "attach" {
        return Err("React Native supports request: attach only".into());
    }
    let origin = metro_origin(config)?.origin().ascii_serialization();
    let project = config.get("projectRoot").map_or(Ok(root), |v| {
        v.as_str()
            .filter(|s| !s.is_empty())
            .ok_or("projectRoot must be a non-empty string")
    })?;
    let id = config
        .get("targetId")
        .map(|v| v.as_str().ok_or("targetId must be a string"))
        .transpose()?;
    let trace = config
        .get("trace")
        .map_or(Ok(false), |v| v.as_bool().ok_or("trace must be a boolean"))?;
    let targets = discovery
        .as_array()
        .ok_or("Metro /json/list must return an array")?;
    let candidates: Vec<_> = targets
        .iter()
        .filter(|target| {
            target["id"].as_str().is_some()
                && id.is_none_or(|id| target["id"].as_str() == Some(id))
                && target["webSocketDebuggerUrl"]
                    .as_str()
                    .and_then(|s| Url::parse(s).ok())
                    .is_some_and(|u| {
                        matches!(u.scheme(), "ws" | "wss")
                            && u.username().is_empty()
                            && u.password().is_none()
                    })
        })
        .collect();
    let target = match candidates.as_slice() {
        [] => return Err(
            "No matching Metro inspector target. Open your development build and check targetId."
                .into(),
        ),
        [target] => target,
        _ => {
            return Err(format!(
                "Multiple Metro targets. Set targetId to one of: {}",
                candidates
                    .iter()
                    .filter_map(|v| v["id"].as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
    };
    let mut ws =
        Url::parse(target["webSocketDebuggerUrl"].as_str().unwrap()).map_err(|e| e.to_string())?;
    let pairs: Vec<_> = ws
        .query_pairs()
        .filter(|(k, _)| k != "type" && k != "userAgent")
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    ws.query_pairs_mut()
        .clear()
        .extend_pairs(pairs)
        .append_pair("type", "vscode")
        .append_pair("userAgent", "zed-react-native-debugger/0.1.0");
    Ok(json!({
        "type": "pwa-node", "request": "attach", "cwd": project,
        "localRoot": project, "remoteRoot": origin,
        "remoteHostHeader": &origin[origin.find("://").unwrap() + 3..],
        "websocketAddress": ws.as_str(), "sourceMaps": true,
        "pauseForSourceMap": true, "outFiles": [], "sourceMapPathOverrides": {},
        "resolveSourceMapLocations": ["!**/__prelude__/**", "!webpack:**", "!**/node_modules/react-devtools-core/**"],
        "trace": trace, "restart": false
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn targets() -> Value {
        json!([{ "id": "android", "webSocketDebuggerUrl": "ws://localhost:8081/inspector/debug?device=phone&page=1" }])
    }

    #[test]
    fn resolves_hermes_and_source_maps_for_the_app_root() {
        let config = configure(&json!({"request":"attach"}), &targets(), "/app").unwrap();
        assert_eq!(config["type"], "pwa-node");
        assert_eq!(config["cwd"], "/app");
        assert_eq!(config["localRoot"], "/app");
        assert_eq!(config["remoteRoot"], "http://localhost:8081");
        assert_eq!(config["remoteHostHeader"], "localhost:8081");
        assert_eq!(config["sourceMaps"], true);
        assert_eq!(config["pauseForSourceMap"], true);
        assert_eq!(config["outFiles"], json!([]));
        let ws = Url::parse(config["websocketAddress"].as_str().unwrap()).unwrap();
        assert!(ws.query_pairs().any(|(k, v)| k == "device" && v == "phone"));
        assert!(ws
            .query_pairs()
            .any(|(k, v)| k == "userAgent" && v.starts_with("zed-")));
    }

    #[test]
    fn selects_exact_target_without_silently_picking_a_device() {
        let mut targets = targets();
        targets.as_array_mut().unwrap().push(json!({"id":"ios", "webSocketDebuggerUrl":"ws://localhost:8081/inspector/debug?device=ios"}));
        assert!(configure(&json!({"request":"attach"}), &targets, "/app")
            .unwrap_err()
            .contains("Multiple"));
        let config = configure(&json!({"request":"attach", "targetId":"ios", "metroUrl":"http://127.0.0.1:8082", "projectRoot":"/app/mobile", "trace":true}), &targets, "/app").unwrap();
        assert_eq!(config["cwd"], "/app/mobile");
        assert_eq!(config["remoteHostHeader"], "127.0.0.1:8082");
        assert_eq!(config["trace"], true);
        assert!(config["websocketAddress"]
            .as_str()
            .unwrap()
            .contains("device=ios"));
    }

    #[test]
    fn rejects_unavailable_targets_and_invalid_configuration() {
        for config in [
            json!({"request":"launch"}),
            json!({"request":"attach","targetId":"missing"}),
            json!({"request":"attach","metroUrl":"file:///tmp"}),
            json!({"request":"attach","metroUrl":"http://user:secret@localhost:8081"}),
            json!({"request":"attach","trace":"yes"}),
            json!({"request":"attach","typo":true}),
        ] {
            assert!(configure(&config, &targets(), "/app").is_err());
        }
        assert!(configure(&json!({"request":"attach"}), &json!([]), "/app").is_err());
        assert!(configure(&json!({"request":"attach"}), &json!({}), "/app").is_err());
    }
}
