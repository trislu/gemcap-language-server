use ropey::Rope;

#[derive(Debug, Clone, Default)]
pub(crate) struct Gemtext {
    pub(crate) rope: Rope,
    pub(crate) version: i32,
}

impl Gemtext {
    pub fn new(text: &str, version: i32) -> Self {
        Gemtext {
            rope: Rope::from_str(text),
            version,
        }
    }
}
