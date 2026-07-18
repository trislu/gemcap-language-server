use ropey::Rope;
use tree_sitter_gemtext::{Token, tokenize};

#[derive(Debug, Clone, Default)]
pub(crate) struct Gemtext {
    pub(crate) rope: Rope,
    pub(crate) version: i32,
    pub(crate) tokens: Vec<Token>,
}

impl Gemtext {
    pub fn new(text: &str, version: i32) -> Self {
        Gemtext {
            rope: Rope::from_str(text),
            version,
            tokens: tokenize(text).unwrap_or_default(),
        }
    }
}
