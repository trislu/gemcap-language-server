use std::str::FromStr;

use tower_lsp_server::ls_types::{GotoDefinitionResponse, LocationLink, Position, Range, Uri};
use tree_sitter_gemtext::TokenType::LinkUrl;

use crate::{config::Config, gemtext::Gemtext};

pub(crate) fn handle(
    workspace_root: &str,
    config: &Config,
    gemtext: &Gemtext,
    pos: &Position,
) -> Option<GotoDefinitionResponse> {
    let line = pos.line as usize;
    let url_token = gemtext
        .filter_tokens(|t| {
            (t.0 == LinkUrl)
            //&& t.1.contains(&(pos.character as usize))
            && (gemtext.rope.byte_to_line(t.1.start) == line)
        })
        .first()
        .cloned()?;

    let line_start = gemtext.rope.line_to_byte(line);
    let token_text = gemtext.byte_slice(url_token.1.clone())?;
    // TODO: improve tree-sitter-gemtext to handle whitespace
    let leading = token_text.len() - token_text.trim_start().len();
    let trailing = token_text.len() - token_text.trim_end().len();
    let url_text = token_text.trim();
    if url_text.starts_with("gemini://") {
        let capsule = config.capsule_address.as_ref()?;
        if !url_text.starts_with(capsule) {
            return None; // not your capsule
        }
        let rel_path = url_text[capsule.len()..].trim_start_matches('/');
        let local_uri_str = url::Url::parse(&format!("{}/", workspace_root.trim_end_matches('/')))
            .ok()?
            .join(rel_path)
            .ok()?
            .to_string();
        let Ok(local_uri) = Uri::from_str(&local_uri_str) else {
            return None;
        };
        let url_range = Range {
            start: Position {
                line: pos.line,
                character: (gemtext.rope.byte_to_char(url_token.1.start + leading)
                    - gemtext.rope.byte_to_char(line_start)) as u32,
            },
            end: Position {
                line: pos.line,
                character: (gemtext.rope.byte_to_char(url_token.1.end - trailing)
                    - gemtext.rope.byte_to_char(line_start)) as u32,
            },
        };
        return Some(GotoDefinitionResponse::Link(vec![LocationLink {
            origin_selection_range: Some(url_range),
            target_uri: local_uri,
            target_range: Range::default(),
            target_selection_range: Range::default(),
        }]));
    }

    None
}
