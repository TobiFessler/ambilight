//! REST API configuration

use serde::Deserialize;

/// REST API configuration
#[derive(Debug, Clone, Deserialize)]
pub struct ApiConfig {
    /// Enable REST API server
    #[serde(default)]
    pub enabled: bool,
    /// Host address to bind to
    #[serde(default = "default_api_host")]
    pub host: String,
    /// Port to listen on
    #[serde(default = "default_api_port")]
    pub port: u16,
    /// Path to web frontend directory (serves static files if set)
    #[serde(default)]
    pub web_dir: Option<String>,
}

fn default_api_host() -> String {
    "127.0.0.1".into()
}

fn default_api_port() -> u16 {
    7865
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            host: default_api_host(),
            port: default_api_port(),
            web_dir: None,
        }
    }
}
