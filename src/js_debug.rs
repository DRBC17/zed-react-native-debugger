use std::{env, path::Path};
use zed_extension_api::{self as zed, DownloadedFileType};

const JS_DEBUG_VERSION: &str = "v1.117.0";

pub(crate) fn server_path(supplied: Option<String>) -> Result<String, String> {
    if let Some(path) = supplied {
        return Ok(path);
    }
    let directory = format!("js-debug-{JS_DEBUG_VERSION}");
    let relative = format!("{directory}/js-debug/src/dapDebugServer.js");
    if !Path::new(&relative).is_file() {
        let url = format!("https://github.com/microsoft/vscode-js-debug/releases/download/{JS_DEBUG_VERSION}/js-debug-dap-{JS_DEBUG_VERSION}.tar.gz");
        zed::download_file(&url, &directory, DownloadedFileType::GzipTar)?;
    }
    if !Path::new(&relative).is_file() {
        return Err("Downloaded js-debug archive has no src/dapDebugServer.js".into());
    }
    Ok(env::current_dir()
        .map_err(|e| e.to_string())?
        .join(relative)
        .to_string_lossy()
        .into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_the_supplied_js_debug_entrypoint() {
        let path = "/custom/js-debug/src/dapDebugServer.js";
        assert_eq!(server_path(Some(path.into())).unwrap(), path);
    }
}
