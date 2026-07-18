use std::ops::Range;

use ropey::Rope;
use strum::IntoEnumIterator;
use tower_lsp_server::ls_types::{
    SemanticToken, SemanticTokenType, SemanticTokens, SemanticTokensFullOptions,
    SemanticTokensLegend, SemanticTokensOptions, SemanticTokensResult,
    SemanticTokensServerCapabilities,
};
use tree_sitter_gemtext::{Token, TokenType, tokenize};

use crate::{client::Window, gemtext::Gemtext, info};

fn to_semantic_token_type(val: TokenType) -> SemanticTokenType {
    // (see also https://code.visualstudio.com/api/language-extensions/semantic-highlight-guide#standard-token-types-and-modifiers)
    match val {
        TokenType::Blockquote => SemanticTokenType::KEYWORD,
        TokenType::BlockquoteText => SemanticTokenType::REGEXP,
        TokenType::Heading => SemanticTokenType::KEYWORD,
        TokenType::HeadingText => SemanticTokenType::MACRO,
        TokenType::Link => SemanticTokenType::KEYWORD,
        TokenType::LinkLabel => SemanticTokenType::COMMENT,
        TokenType::LinkUrl => SemanticTokenType::NAMESPACE,
        TokenType::List => SemanticTokenType::KEYWORD,
        TokenType::ListText => SemanticTokenType::TYPE_PARAMETER,
        TokenType::PreformattedBegin => SemanticTokenType::KEYWORD,
        TokenType::PreformattedEnd => SemanticTokenType::KEYWORD,
        TokenType::PreformattedText => SemanticTokenType::FUNCTION,
        TokenType::Text => SemanticTokenType::STRING,
    }
}

pub(crate) fn capability() -> SemanticTokensServerCapabilities {
    SemanticTokensServerCapabilities::SemanticTokensOptions(SemanticTokensOptions {
        legend: SemanticTokensLegend {
            token_types: TokenType::iter().map(to_semantic_token_type).collect(),
            token_modifiers: vec![],
        },
        full: Some(SemanticTokensFullOptions::Bool(true)),
        ..Default::default()
    })
}

// see https://github.com/microsoft/vscode-extension-samples/blob/5ae1f7787122812dcc84e37427ca90af5ee09f14/semantic-tokens-sample/vscode.proposed.d.ts#L71
fn retard_encode(rope: &Rope, prev: Range<usize>, token: &Token) -> SemanticToken {
    let (token_type, range) = (token.0 as u32, token.1.clone());
    let prev_line = rope.byte_to_line(prev.start);
    let cur_line = rope.byte_to_line(range.start);
    let delta_line = (cur_line - prev_line) as u32;
    SemanticToken {
        delta_line,
        delta_start: match delta_line > 0 {
            true => (range.start - rope.line_to_byte(cur_line)) as u32,
            false => (range.start - prev.start) as u32,
        },
        length: (range.end - range.start) as u32,
        token_type,
        token_modifiers_bitset: 0,
    }
}

fn to_semantic_tokens(rope: &Rope, tokens: Vec<Token>) -> Vec<SemanticToken> {
    let mut semantic_tokens = vec![];
    let mut prev_range = 0..0;
    for token in tokens {
        semantic_tokens.push(retard_encode(rope, prev_range.clone(), &token));
        prev_range = token.1.clone();
    }
    Window::log_sync(info!(format!("semantic tokens: {:?}", semantic_tokens)));
    semantic_tokens
}

pub(crate) fn parse_from(gemtext: &Gemtext) -> Option<SemanticTokensResult> {
    Some(SemanticTokensResult::Tokens(SemanticTokens {
        result_id: Some(gemtext.version.to_string()),
        data: tokenize(&gemtext.rope.to_string())
            .map_or(vec![], |tokens| to_semantic_tokens(&gemtext.rope, tokens)),
    }))
}
