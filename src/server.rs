use std::sync::OnceLock;

use moka::future::Cache;
use tower_lsp_server::{
    Client, LanguageServer, jsonrpc,
    ls_types::{
        ConfigurationItem, DeleteFilesParams, DidChangeConfigurationParams,
        DidChangeTextDocumentParams, DidOpenTextDocumentParams, InitializeParams, InitializeResult,
        InitializedParams, ServerCapabilities, ServerInfo, TextDocumentSyncCapability,
        TextDocumentSyncKind, Uri,
    },
};

use crate::{
    client::{self, Window, get_client},
    config::Config,
    gemtext::Gemtext,
    info, warning,
};

#[derive(Debug)]
pub struct Server {
    root_uri: OnceLock<Uri>,
    config_cache: Cache<String, Config>,
    gemtext_cache: Cache<String, Gemtext>,
}

impl Server {
    pub fn new(c: Client) -> Self {
        client::init(c);
        Self {
            root_uri: OnceLock::new(),
            config_cache: Cache::new(256),
            gemtext_cache: Cache::new(4096),
        }
    }
}

impl LanguageServer for Server {
    async fn initialize(&self, params: InitializeParams) -> jsonrpc::Result<InitializeResult> {
        #[allow(deprecated)]
        if let Some(uri) = params.root_uri {
            let _ = self.root_uri.set(uri);
        }
        Ok(InitializeResult {
            server_info: Some(ServerInfo {
                name: "Gemcap Language Server".to_owned(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                ..Default::default()
            },
            ..Default::default()
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        Window::async_log(info!("[Server] initialized.")).await;

        // Fetch the initial config from the client via workspace/configuration,
        // scoped to this workspace folder.
        if let Some(uri) = self.root_uri.get() {
            if let Some(client) = get_client() {
                let item = ConfigurationItem {
                    scope_uri: Some(uri.clone()),
                    section: None,
                };
                if let Ok(values) = client.configuration(vec![item]).await
                    && let Some(value) = values.into_iter().next()
                    && let Ok(config) = serde_json::from_value::<Config>(value)
                {
                    self.config_cache.insert(uri.to_string(), config).await;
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
        if let Some(uri) = self.root_uri.get() {
            self.config_cache.insert(uri.to_string(), config).await;
        }
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri.to_string();
        Window::async_log(info!(format!("did_open: {uri}"))).await;
        self.gemtext_cache
            .insert(uri, Gemtext::new(params.text_document.text.as_str()))
            .await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri.to_string();
        Window::async_log(info!(format!("did_change: {uri}"))).await;
        for change_event in &params.content_changes {
            if change_event.range.is_some() {
                Window::async_log(warning!(format!("unsupported incremental change"))).await;
            } else {
                self.gemtext_cache
                    .insert(uri.clone(), Gemtext::new(&change_event.text))
                    .await;
            }
        }
    }

    async fn did_delete_files(&self, params: DeleteFilesParams) {
        for file_deletion in &params.files {
            let uri = &file_deletion.uri;
            Window::async_log(info!(format!("did_delete_files: {uri}"))).await;
            self.gemtext_cache.remove(uri).await;
        }
    }
}
