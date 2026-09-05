# Language support for `gemtext`

[![GitHub Release](https://img.shields.io/github/v/release/trislu/gemcap-language-server.svg)](https://github.com/trislu/gemcap-language-server/releases)
[![Rust CI](https://github.com/trislu/gemcap-language-server/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/rust-ci.yml)
[![Cargo Publish](https://github.com/trislu/gemcap-language-server/actions/workflows/cargo-publish.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/cargo-publish.yml)
[![Latest Version](https://img.shields.io/crates/v/gemcap-language-server.svg)](https://crates.io/crates/gemcap-language-server)
[![License](https://img.shields.io/crates/l/gemcap-language-server.svg)](https://github.com/trislu/gemcap-language-server/blob/master/LICENSE)

_This is a zed extension for [gemtext](https://geminiprotocol.net/docs/gemtext.gmi), via the [LSP(Language Server Protocol)](https://microsoft.github.io/language-server-protocol/)._

# Demo

<p align="center">
  <img src="https://raw.githubusercontent.com/trislu/gemcap-language-server/master/resources/screenshots/20260905-zed.png" alt="zed" width="800">
</p>

## LSP features (WIP)

|Feature|LSP request|Description|
|---|---|---|
|`Diagnostic`|_textDocument/diagnostic_|Display error on invalid URLs, see [gemtext-specification](https://geminiprotocol.net/docs/gemtext-specification.gmi).|
|`Completion`|_textDocument/completion_|Type <kbd>?</kbd> in the first column to trigger completions.|
|`Folding Range`|_textDocument/foldingRange_|Fold the _preformatted(```)_  sections.|
|`Goto Definition`|_textDocument/definition_|Navigate between local `.gmi` files.|
|`Semantic Tokens`|_textDocument/semanticTokens/full_|Additional highlight support.|

## Install `gemcap-language-server`

1. Via cargo (_recommended_): `cargo install gemcap-language-server`
2. Build from source: <https://github.com/trislu/gemcap-language-server>
3. Via download [gemcap-language-server/releases](https://github.com/trislu/gemcap-language-server/releases/)

## Settings

> Here is an example of `zed: settings` or `zed: project settings`, see more detail: [src/lib.rs](src/lib.rs):

```json
{
  "lsp": {
    "gemtext": {
      "binary": {
        "path": "/path/to/gemcap-language-server"
      },
      "settings": {
        "capsule_address": "gemini://foo.com"
      }
    }
  },
  "semantic_tokens": "combined" // or "full"
}
```
