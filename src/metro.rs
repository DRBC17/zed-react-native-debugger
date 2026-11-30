use url::Url;
use zed_extension_api::{
    http_client::{HttpMethod, HttpRequest},
    serde_json::Value,
};

pub(crate) fn discover(origin: &Url) -> Result<Value, String> {
    let response = HttpRequest::builder()
        .method(HttpMethod::Get)
        .url(
            origin
                .join("json/list")
                .map_err(|e| e.to_string())?
                .as_str(),
        )
        .build()?
        .fetch()
        .map_err(|e| format!("Cannot discover Metro inspector targets: {e}"))?;
    let targets: Value = serde_json::from_slice(&response.body)
        .map_err(|e| format!("Invalid Metro discovery response: {e}"))?;
    Ok(targets)
}
