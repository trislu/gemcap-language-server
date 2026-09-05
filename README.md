# 💊 gemcap-language-server

[![Rust CI](https://github.com/trislu/gemcap-language-server/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/rust-ci.yml)
[![Cargo Publish](https://github.com/trislu/gemcap-language-server/actions/workflows/cargo-publish.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/cargo-publish.yml)
[![Latest Version](https://img.shields.io/crates/v/gemcap-language-server.svg)](https://crates.io/crates/gemcap-language-server)
[![License](https://img.shields.io/crates/l/gemcap-language-server.svg)](LICENSE)
[![Visual Studio Marketplace Version](https://vsmarketplacebadges.dev/version-short/k19.gemtext.png)](https://marketplace.visualstudio.com/items?itemName=k19.gemtext)

## You don't need this, unless 👇

- You want *LSP* to write [gemini](https://geminiprotocol.net/docs/) capsules, 🤡 like me.
- You want to experience developing *LSP*💩 for editors.

## If you really 🗿

### Configuration

See [src/config.rs](src/config.rs)

### LSP features (WIP)

See [src/server.rs](src/server.rs)

|Feature|LSP request|Description|
|---|---|---|
|`Diagnostic`|*textDocument/diagnostic*|Display error on invalid URLs, see [gemtext-specification](https://geminiprotocol.net/docs/gemtext-specification.gmi).|
|`Completion`|*textDocument/completion*|Type <kbd>?</kbd> in the first column to trigger completions.|
|`Folding Range`|*textDocument/foldingRange*|Fold the *preformatted(```)*  sections.|
|`Goto Definition`|*textDocument/definition*|Navigate between local `.gmi` files.|
|`Semantic Tokens`|*textDocument/semanticTokens/full*|Additional highlight support.|

---

## Supported Clients

```bash
# tree -L 1 clients/
clients/
├── vscode
└── zed
```

<p align="center">
  <a href="clients/vscode">vscode</a>
</p>

<p align="center">
  <img src="resources/screenshots/20260905-vscode.png" alt="vscode" width="800">
</p>

<p align="center">
  <a href="clients/zed">zed</a>
</p>

<p align="center">
  <img src="resources/screenshots/20260905-zed.png" alt="zed" width="800">
</p>
