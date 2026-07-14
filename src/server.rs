use std::sync::OnceLock;

use tower_lsp_server::{
    Client, LanguageServer, jsonrpc,
    ls_types::{InitializeParams, InitializeResult, InitializedParams, WorkspaceFolder},
};

use crate::{
    client::{self, Window},
    info,
};

#[derive(Debug)]
pub struct Server {
    workspace: OnceLock<WorkspaceFolder>,
}

impl Server {
    pub fn new(c: Client) -> Self {
        client::init(c);
        Self {
            workspace: OnceLock::new(),
        }
    }
}

impl LanguageServer for Server {
    async fn initialize(&self, params: InitializeParams) -> jsonrpc::Result<InitializeResult> {
        if let Some(ws) = params.workspace_folders {
            // let's support one workspace for now
            ws.first().map(|w| self.workspace.set(w.clone()));
        }
        Ok(InitializeResult::default())
    }

    async fn initialized(&self, _: InitializedParams) {
        Window::async_log(info!("[Server] initialized.")).await;
    }

    async fn shutdown(&self) -> jsonrpc::Result<()> {
        Window::async_log(info!("[Server] shutdown :)")).await;
        Ok(())
    }
}
