use std::ops::Range;

use ropey::Rope;
use strum::IntoEnumIterator;
use tower_lsp_server::ls_types::{
    SemanticToken, SemanticTokenType, SemanticTokens, SemanticTokensFullOptions,
    SemanticTokensLegend, SemanticTokensOptions, SemanticTokensResult,
    SemanticTokensServerCapabilities,
};
use tree_sitter_gemtext::{Token, TokenType};

use crate::gemtext::Gemtext;

// TODO: customize mapping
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

/// Returns the number of UTF-16 code units in a byte range of the rope.
///
/// LSP semantic token positions use UTF-16 code unit offsets, but tree-sitter
/// and ropey store text as UTF-8. For ASCII text, byte and UTF-16 offsets are
/// identical, but multi-byte characters (e.g., Chinese) span 3 UTF-8 bytes but
/// only 1 UTF-16 code unit, so a direct byte-offset delta would be incorrect.
fn byte_range_to_utf16_len(rope: &Rope, range: Range<usize>) -> u32 {
    rope.get_byte_slice(range)
        .map(|s| s.chars().map(|c| c.len_utf16()).sum::<usize>() as u32)
        .unwrap_or(0)
}

/// Encodes a single token into VS Code's delta-based semantic token format.
///
/// See: https://github.com/microsoft/vscode-extension-samples/blob/5ae1f7787122812dcc84e37427ca90af5ee09f14/semantic-tokens-sample/vscode.proposed.d.ts#L71
fn encode_token(rope: &Rope, prev: Range<usize>, token: &Token) -> SemanticToken {
    let (token_type, range) = (token.0 as u32, &token.1);
    let prev_line = rope.byte_to_line(prev.start);
    let cur_line = rope.byte_to_line(range.start);
    let delta_line = (cur_line - prev_line) as u32;

    let delta_start = if delta_line > 0 {
        let line_start_byte = rope.line_to_byte(cur_line);
        byte_range_to_utf16_len(rope, line_start_byte..range.start)
    } else {
        byte_range_to_utf16_len(rope, prev.start..range.start)
    };

    let length = byte_range_to_utf16_len(rope, range.start..range.end);

    SemanticToken {
        delta_line,
        delta_start,
        length,
        token_type,
        token_modifiers_bitset: 0,
    }
}

fn to_semantic_tokens(rope: &Rope, tokens: &[Token]) -> Vec<SemanticToken> {
    let mut semantic_tokens = Vec::with_capacity(tokens.len());
    let mut prev_range = 0..0;
    for token in tokens {
        semantic_tokens.push(encode_token(rope, prev_range, token));
        prev_range = token.1.clone();
    }
    semantic_tokens
}

pub(crate) fn parse_from(gemtext: &Gemtext) -> SemanticTokensResult {
    SemanticTokensResult::Tokens(SemanticTokens {
        result_id: Some(gemtext.version.to_string()),
        data: to_semantic_tokens(&gemtext.rope, &gemtext.tokens),
    })
}
