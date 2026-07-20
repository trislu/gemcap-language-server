# 💊 gemcap-language-server

[![Rust CI](https://github.com/trislu/gemcap-language-server/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/rust-ci.yml)
[![Cargo Publish](https://github.com/trislu/gemcap-language-server/actions/workflows/cargo-publish.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/cargo-publish.yml)
[![Latest Version](https://img.shields.io/crates/v/gemcap-language-server.svg)](https://crates.io/crates/gemcap-language-server)
[![License](https://img.shields.io/crates/l/gemcap-language-server.svg)](LICENSE)
[![Version](https://img.shields.io/badge/dynamic/json?label=Visual%20Studio%20Marketplace&prefix=v&query=%24.version&url=https%3A%2F%2Fvscode-badge.azurewebsites.net%2Fapi%2Fget%2Fk19.gemtext)](https://marketplace.visualstudio.com/items?itemName=k19.gemtext)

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
