use std::sync::OnceLock;

use moka::future::Cache;
use tower_lsp_server::{
    Client, LanguageServer,
    jsonrpc::{self, Error},
    ls_types::{
        CompletionParams, CompletionResponse, ConfigurationItem, DeleteFilesParams,
        DiagnosticOptions, DiagnosticServerCapabilities, DidChangeConfigurationParams,
        DidChangeTextDocumentParams, DidOpenTextDocumentParams, DocumentDiagnosticParams,
        DocumentDiagnosticReportResult, FoldingRange, FoldingRangeParams,
        FoldingRangeProviderCapability, GotoDefinitionParams, GotoDefinitionResponse,
        InitializeParams, InitializeResult, InitializedParams, OneOf, SemanticTokensParams,
        SemanticTokensResult, ServerCapabilities, ServerInfo, TextDocumentSyncCapability,
        TextDocumentSyncKind, Uri,
    },
};

use crate::{
    client::{self, Window, Workspace},
    completion,
    config::Config,
    diagnostic, fold,
    gemtext::Gemtext,
    goto, info, semantic_token, warning,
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
                definition_provider: Some(OneOf::Left(true)),
                completion_provider: Some(completion::capability()),
                diagnostic_provider: Some(DiagnosticServerCapabilities::Options(
                    DiagnosticOptions::default(),
                )),
                ..Default::default()
            },
            ..Default::default()
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        Window::log(info!("[Server] initialized.")).await;
        if let Some(uri) = self.root_uri.get() {
            Window::log(info!(format!("Setup config for {}.", uri.to_string()))).await;
            let item = ConfigurationItem {
                scope_uri: Some(uri.clone()),
                section: Some("gemtext".to_owned()),
            };
            if let Ok(values) = Workspace::configuration(vec![item]).await
                && let Some(value) = values.into_iter().next()
                && let Ok(config) = serde_json::from_value::<Config>(value)
            {
                Window::log(info!(format!("config: {:#?}", config))).await;
                self.config_cache.insert(uri.to_string(), config).await;
            }
        }
    }

    async fn shutdown(&self) -> jsonrpc::Result<()> {
        Window::log(info!("[Server] shutdown :)")).await;
        Ok(())
    }

    async fn did_change_configuration(&self, params: DidChangeConfigurationParams) {
        Window::log(info!(format!("did_change_configuration {:?}", params))).await;
        let Some(uri) = self.root_uri.get() else {
            return;
        };
        if let Ok(config) = serde_json::from_value::<Config>(params.settings) {
            Window::log(info!(format!("update config for {:?}", uri.to_string()))).await;
            self.config_cache.insert(uri.to_string(), config).await;
        }
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri.to_string();
        Window::log(info!(format!("did_open: {uri}"))).await;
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
        Window::log(info!(format!("did_change: {uri}"))).await;
        for change_event in &params.content_changes {
            if change_event.range.is_some() {
                Window::log(warning!(format!("unsupported incremental change"))).await;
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
            Window::log(info!(format!("did_delete_file: {uri}"))).await;
            self.gemtext_cache.remove(uri).await;
        }
    }

    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> jsonrpc::Result<Option<SemanticTokensResult>> {
        let uri = &params.text_document.uri.to_string();
        Window::log(info!(format!("semantic_tokens_full: {uri}"))).await;
        match self.gemtext_cache.get(uri).await {
            Some(gemtext) => Ok(Some(semantic_token::parse_from(&gemtext))),
            None => Err(Error::internal_error()),
        }
    }

    async fn folding_range(
        &self,
        params: FoldingRangeParams,
    ) -> jsonrpc::Result<Option<Vec<FoldingRange>>> {
        let uri = &params.text_document.uri.to_string();
        Window::log(info!(format!("folding_range: {uri}"))).await;
        match self.gemtext_cache.get(uri).await {
            Some(gemtext) => Ok(Some(fold::parse_from(&gemtext))),
            None => Err(Error::internal_error()),
        }
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> jsonrpc::Result<Option<GotoDefinitionResponse>> {
        let uri = &params
            .text_document_position_params
            .text_document
            .uri
            .to_string();
        Window::log(info!(format!("goto_definition from {uri}"))).await;

        let workspace_uri = self.root_uri.get().ok_or(Error::internal_error())?;
        let Some(config) = self.config_cache.get(&workspace_uri.to_string()).await else {
            Window::log(info!(format!("config not cached: {:?}", workspace_uri))).await;
            return Ok(None);
        };
        let Some(gemtext) = self.gemtext_cache.get(uri).await else {
            Window::log(warning!(format!("failed to found gemtext: {uri}"))).await;
            return Ok(None);
        };
        Ok(goto::handle(
            &workspace_uri.to_string(),
            &config,
            &gemtext,
            &params.text_document_position_params.position,
        ))
    }

    async fn completion(
        &self,
        params: CompletionParams,
    ) -> jsonrpc::Result<Option<CompletionResponse>> {
        let uri = &params.text_document_position.text_document.uri.to_string();
        Window::log(info!(format!("completion: {uri}"))).await;

        let pos = params.text_document_position.position;
        if let Some(ctx) = params.context
            && let Some(trigger) = ctx.trigger_character
        {
            Window::log(info!(format!("trigger gemtext completion: {:?}", pos))).await;
            return Ok(completion::handle(trigger, pos));
        }
        Ok(None)
    }

    async fn diagnostic(
        &self,
        params: DocumentDiagnosticParams,
    ) -> jsonrpc::Result<DocumentDiagnosticReportResult> {
        let uri = &params.text_document.uri.to_string();
        Window::log(info!(format!("diagnostic: {uri}"))).await;
        let Some(gemtext) = self.gemtext_cache.get(uri).await else {
            Window::log(warning!(format!("failed to found gemtext: {uri}"))).await;
            return Err(Error::internal_error());
        };
        Ok(diagnostic::handle(&gemtext))
    }
}
