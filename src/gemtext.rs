use ropey::Rope;
use tree_sitter_gemtext::{Token, tokenize};

#[derive(Debug, Clone, Default)]
pub(crate) struct Gemtext {
    rope: Rope,
    tokens: Vec<Token>,
}

impl Gemtext {
    pub fn new(text: &str) -> Self {
        Gemtext {
            rope: Rope::from_str(text),
            tokens: tokenize(text).unwrap_or_default(),
        }
    }
}
