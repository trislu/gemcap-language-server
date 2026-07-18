use std::sync::OnceLock;

use moka::future::Cache;
use tower_lsp_server::{
    Client, LanguageServer,
    jsonrpc::{self, Error},
    ls_types::{
        ConfigurationItem, DeleteFilesParams, DidChangeConfigurationParams,
        DidChangeTextDocumentParams, DidOpenTextDocumentParams, FoldingRange, FoldingRangeParams,
        FoldingRangeProviderCapability, InitializeParams, InitializeResult, InitializedParams,
        SemanticTokensParams, SemanticTokensResult, ServerCapabilities, ServerInfo,
        TextDocumentSyncCapability, TextDocumentSyncKind, Uri,
    },
};

use crate::{
    client::{self, Window, Workspace},
    config::Config,
    fold,
    gemtext::Gemtext,
    info, semantic_token, warning,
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
                semantic_tokens_provider: Some(semantic_token::capability()),
                folding_range_provider: Some(FoldingRangeProviderCapability::Simple(true)),
                ..Default::default()
            },
            ..Default::default()
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        Window::async_log(info!("[Server] initialized.")).await;
        if let Some(uri) = self.root_uri.get() {
            Window::async_log(info!(format!("Setup config for {}.", uri.to_string()))).await;
            let item = ConfigurationItem {
                scope_uri: Some(uri.clone()),
                section: Some("gemtext".to_owned()),
            };
            if let Ok(values) = Workspace::configuration(vec![item]).await
                && let Some(value) = values.into_iter().next()
                && let Ok(config) = serde_json::from_value::<Config>(value)
            {
                Window::async_log(info!(format!("config: {:#?}", config))).await;
                self.config_cache.insert(uri.to_string(), config).await;
            }
        }
    }

    async fn shutdown(&self) -> jsonrpc::Result<()> {
        Window::async_log(info!("[Server] shutdown :)")).await;
        Ok(())
    }

    async fn did_change_configuration(&self, _: DidChangeConfigurationParams) {
        Window::async_log(info!("[Server] config changed")).await;
        // didChangeConfiguration sends the full flat VS Code settings
        // (e.g. { "gemtext.address": "...", "editor.fontSize": 14 }).
        // We extract the "gemtext" section to rebuild a scoped config.
        let Some(uri) = self.root_uri.get() else {
            return;
        };
        // Re-fetch config via workspace/configuration to get the
        // properly scoped settings matching our section.
        let item = ConfigurationItem {
            scope_uri: Some(uri.clone()),
            section: Some("gemtext".to_owned()),
        };
        if let Ok(values) = Workspace::configuration(vec![item]).await
            && let Some(value) = values.into_iter().next()
            && let Ok(config) = serde_json::from_value::<Config>(value)
        {
            self.config_cache.insert(uri.to_string(), config).await;
        }
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri.to_string();
        Window::async_log(info!(format!("did_open: {uri}"))).await;
        self.gemtext_cache
            .insert(
                uri,
                Gemtext::new(
                    params.text_document.text.as_str(),
                    params.text_document.version,
                ),
            )
            .await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri.to_string();
        Window::async_log(info!(format!("did_change: {uri}"))).await;
        for change_event in &params.content_changes {
            if change_event.range.is_some() {
                Window::async_log(warning!(format!("unsupported incremental change"))).await;
            } else {
                // Full document sync: the text is the complete new content.
                self.gemtext_cache
                    .insert(
                        uri.clone(),
                        Gemtext::new(&change_event.text, params.text_document.version),
                    )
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

    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> jsonrpc::Result<Option<SemanticTokensResult>> {
        let uri = &params.text_document.uri.to_string();
        Window::async_log(info!(format!("semantic_tokens_full: {uri}"))).await;
        match self.gemtext_cache.get(uri).await {
            Some(gemtext) => Ok(semantic_token::parse_from(&gemtext)),
            None => Err(Error::internal_error()),
        }
    }

    async fn folding_range(
        &self,
        params: FoldingRangeParams,
    ) -> jsonrpc::Result<Option<Vec<FoldingRange>>> {
        //Ok(Some(vec![]))
        let uri = &params.text_document.uri.to_string();
        Window::async_log(info!(format!("semantic_tokens_full: {uri}"))).await;
        match self.gemtext_cache.get(uri).await {
            Some(gemtext) => Ok(Some(fold::parse_from(&gemtext))),
            None => Err(Error::internal_error()),
        }
    }
}
