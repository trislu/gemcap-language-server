use std::sync::OnceLock;

use moka::future::Cache;
use tower_lsp_server::{
    Client, LanguageServer, jsonrpc,
    ls_types::{
        ConfigurationItem, DidChangeConfigurationParams, InitializeParams, InitializeResult,
        InitializedParams, ServerInfo, WorkspaceFolder,
    },
};

use crate::{
    client::{self, Window, get_client},
    config::Config,
    info,
};

#[derive(Debug)]
pub struct Server {
    workspace: OnceLock<WorkspaceFolder>,
    config_cache: Cache<String, Config>,
}

impl Server {
    pub fn new(c: Client) -> Self {
        client::init(c);
        Self {
            workspace: OnceLock::new(),
            config_cache: Cache::new(10_000),
        }
    }

    fn workspace_uri(&self) -> Option<&str> {
        self.workspace.get().map(|w| w.uri.as_str())
    }
}

impl LanguageServer for Server {
    async fn initialize(&self, params: InitializeParams) -> jsonrpc::Result<InitializeResult> {
        if let Some(ws) = params.workspace_folders {
            ws.first().map(|w| self.workspace.set(w.clone()));
        }
        Ok(InitializeResult {
            server_info: Some(ServerInfo {
                name: "Gemcap Language Server".to_owned(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
            ..Default::default()
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        Window::async_log(info!("[Server] initialized.")).await;

        // Fetch the initial config from the client via workspace/configuration,
        // scoped to this workspace folder.
        if let Some(uri) = self.workspace_uri() {
            if let Some(client) = get_client() {
                let item = ConfigurationItem {
                    scope_uri: Some(uri.parse().expect("workspace URI should be valid")),
                    section: None,
                };
                if let Ok(values) = client.configuration(vec![item]).await {
                    if let Some(value) = values.into_iter().next() {
                        if let Ok(config) = serde_json::from_value::<Config>(value) {
                            self.config_cache.insert(uri.to_owned(), config).await;
                        }
                    }
                }
            }
        }
    }

    async fn shutdown(&self) -> jsonrpc::Result<()> {
        Window::async_log(info!("[Server] shutdown :)")).await;
        Ok(())
    }

    async fn did_change_configuration(&self, params: DidChangeConfigurationParams) {
        Window::async_log(info!("[Server] config changed")).await;
        let Ok(config) = serde_json::from_value::<Config>(params.settings) else {
            return;
        };
        // didChangeConfiguration does not carry a workspace identifier,
        // but since the server only supports a single workspace, there is
        // no ambiguity — the config belongs to that one workspace.
        if let Some(uri) = self.workspace_uri() {
            self.config_cache.insert(uri.to_owned(), config).await;
        }
    }
}
