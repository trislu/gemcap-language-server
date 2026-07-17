use std::fmt::Display;
use tokio::sync::OnceCell;
use tower_lsp_server::{Client, ls_types::MessageType};

static CLIENT_INSTANCE: OnceCell<Client> = OnceCell::const_new();

pub(crate) fn init(c: Client) {
    let _ = CLIENT_INSTANCE.set(c);
}

pub(crate) fn get_client() -> Option<Client> {
    CLIENT_INSTANCE.get().cloned()
}

pub(crate) struct Window;

#[macro_export]
macro_rules! info {
    ($msg:expr) => {
        (
            tower_lsp_server::ls_types::MessageType::INFO,
            $msg.to_owned(),
        )
    };
}

#[macro_export]
macro_rules! warning {
    ($msg:expr) => {
        (
            tower_lsp_server::ls_types::MessageType::WARNING,
            $msg.to_owned(),
        )
    };
}

impl Window {
    pub(crate) fn log_sync<M: Display>(m: (MessageType, M)) {
        if let Some(client) = CLIENT_INSTANCE.get() {
            let client = client.clone();
            let msg = m.1.to_string();
            tokio::spawn(async move { client.log_message(m.0, msg).await });
        }
    }

    pub(crate) async fn async_log<M: Display>(m: (MessageType, M)) {
        if let Some(client) = CLIENT_INSTANCE.get() {
            let client = client.clone();
            client.log_message(m.0, m.1).await;
        }
    }
}
