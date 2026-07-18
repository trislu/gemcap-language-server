use once_cell::sync::Lazy;
use rust_embed::Embed;
use serde::Deserialize;
use tower_lsp_server::ls_types::{
    CompletionItem, CompletionItemKind, CompletionOptions, CompletionOptionsCompletionItem,
    CompletionResponse, CompletionTextEdit, Documentation, InsertReplaceEdit, InsertTextFormat,
    InsertTextMode, MarkupContent, MarkupKind, Position, Range,
};

use crate::{client::Window, info};

const TRIGGER: &str = "?";

#[derive(Embed)]
#[folder = "assets/completion"]
struct CompletionAsset;

#[derive(Deserialize)]
struct CompletionAssetItem {
    label: String,
    detail: String,
    new_text: String,
    documentation: String,
}

static ITEMS: Lazy<Vec<CompletionAssetItem>> = Lazy::new(|| {
    let mut items: Vec<CompletionAssetItem> = CompletionAsset::iter()
        .filter_map(|file| {
            let asset = CompletionAsset::get(&file)?;
            let s = std::str::from_utf8(asset.data.as_ref()).ok()?;
            toml::from_str::<CompletionAssetItem>(s).ok()
        })
        .collect();
    items.sort_by(|a, b| a.label.cmp(&b.label));
    items
});

pub(crate) fn capability() -> CompletionOptions {
    CompletionOptions {
        trigger_characters: Some(vec![TRIGGER.to_owned()]),
        completion_item: Some(CompletionOptionsCompletionItem {
            label_details_support: Some(true),
        }),
        ..Default::default()
    }
}

pub(crate) fn provide(trigger: String, position: Position) -> Option<CompletionResponse> {
    if (trigger != TRIGGER) || (position.character != 1) {
        return None;
    }
    let replace_start = Position {
        line: position.line,
        character: position.character.saturating_sub(1), // the '?'
    };
    let range = Range {
        start: replace_start,
        end: position,
    };
    Window::log_sync(info!(format!("text edit range: {:?}", range)));
    Some(CompletionResponse::Array(
        ITEMS
            .iter()
            .map(|def| CompletionItem {
                label: def.label.clone(),
                kind: Some(CompletionItemKind::TEXT),
                detail: Some(def.detail.clone()),
                documentation: Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: def.documentation.clone(),
                })),
                insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                insert_text_mode: Some(InsertTextMode::AS_IS),
                filter_text: Some(TRIGGER.to_owned()),
                text_edit: Some(CompletionTextEdit::InsertAndReplace(InsertReplaceEdit {
                    new_text: def.new_text.clone(),
                    insert: range,
                    replace: range,
                })),
                ..Default::default()
            })
            .collect(),
    ))
}
