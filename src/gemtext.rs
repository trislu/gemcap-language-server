use std::ops::Range;

use ropey::Rope;

use tree_sitter_gemtext::{Token, tokenize};

#[derive(Debug, Clone, Default)]
pub(crate) struct Gemtext {
    pub(crate) rope: Rope,
    pub(crate) version: i32,
    pub(crate) tokens: Vec<Token>,
}

impl Gemtext {
    pub(crate) fn new(text: &str, version: i32) -> Self {
        Gemtext {
            rope: Rope::from_str(text),
            version,
            tokens: tokenize(text).unwrap_or_default(),
        }
    }

    pub(crate) fn filter_tokens<F>(&self, predicate: F) -> Vec<&Token>
    where
        F: Fn(&Token) -> bool,
    {
        self.tokens.iter().filter(|t| predicate(t)).collect()
    }

    pub(crate) fn byte_slice(&self, range: Range<usize>) -> Option<String> {
        self.rope.get_byte_slice(range).map(|s| s.to_string())
    }
}
