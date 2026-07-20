# 💊 gemcap-language-server

[![Rust CI](https://github.com/trislu/gemcap-language-server/actions/workflows/rust.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/rust.yml)
[![Cargo Publish](https://github.com/trislu/gemcap-language-server/actions/workflows/publish.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/publish.yml)
[![Latest Version](https://img.shields.io/crates/v/gemcap-language-server.svg)](https://crates.io/crates/gemcap-language-server)
[![License](https://img.shields.io/crates/l/gemcap-language-server.svg)](LICENSE)
[![Version](https://img.shields.io/vscode-marketplace/v/k19.gemtext.svg)](https://marketplace.visualstudio.com/items?itemName=k19.gemtext)

## You don't need this, unless 👇

- You want *LSP* to write [gemini](https://geminiprotocol.net/docs/) capsules, 🤡 like me.
- You want to experience developing *LSP*💩 for editors.

## If you really 🗿

### Supported clients

```bash
# tree -L 1 clients/
clients/
├── vscode
└── zed
```

### Configuration

See [src/config.rs](src/config.rs)

### LSP features (WIP)

See [src/server.rs](src/server.rs)

|Feature|LSP request|Description|
|---|---|---|
|`Completion`|*textDocument/completion*|Type <kbd>?</kbd> in the first column to trigger completions.|
|`Goto Definition`|*textDocument/definition*|Navigate between local `.gmi` files.|
|`Folding Range`|*textDocument/foldingRange*|Fold the *preformatted(```)*  sections.|
|`Semantic Tokens`|*textDocument/semanticTokens/full*|Additional highlight support.|
