use serde::Deserialize;

/// Configuration for the Gemcap language server.
///
/// Read from the client's workspace settings under the `"gemtext"` section
#[derive(Deserialize, Default, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub struct Config {
    /// The root URL of the Gemini capsule, e.g. `"gemini://example.com"`.
    ///
    /// When set, the server can resolve `gemini://` links that match this
    /// address to local files via go-to-definition.
    pub capsule_address: Option<String>,
}
