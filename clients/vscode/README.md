# Language support for `gemtext`

[![Rust CI](https://github.com/trislu/gemcap-language-server/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/rust-ci.yml)
[![Cargo Publish](https://github.com/trislu/gemcap-language-server/actions/workflows/cargo-publish.yml/badge.svg)](https://github.com/trislu/gemcap-language-server/actions/workflows/cargo-publish.yml)
[![Latest Version](https://img.shields.io/crates/v/gemcap-language-server.svg)](https://crates.io/crates/gemcap-language-server)
[![License](https://img.shields.io/crates/l/gemcap-language-server.svg)](https://github.com/trislu/gemcap-language-server/blob/master/LICENSE)
[![Visual Studio Marketplace Version](https://vsmarketplacebadges.dev/version-short/k19.gemtext.png)](https://marketplace.visualstudio.com/items?itemName=k19.gemtext)
[![Visual Studio Marketplace Installs](https://vsmarketplacebadges.dev/installs-short/k19.gemtext.png)](https://marketplace.visualstudio.com/items?itemName=k19.gemtext)
[![Visual Studio Marketplace Downloads](https://vsmarketplacebadges.dev/downloads-short/k19.gemtext.png)](https://marketplace.visualstudio.com/items?itemName=k19.gemtext)
[![Visual Studio Marketplace Rating](https://vsmarketplacebadges.dev/rating-short/k19.gemtext.png)](https://marketplace.visualstudio.com/items?itemName=k19.gemtext)

_This is a vscode extension for [gemtext](https://geminiprotocol.net/docs/gemtext.gmi), via the [LSP(Language Server Protocol)](https://microsoft.github.io/language-server-protocol/)._

## Demo

<p align="center">
  <img src="https://raw.githubusercontent.com/trislu/gemcap-language-server/master/resources/screenshots/20260905-vscode.png" alt="vscode" width="800">
</p>

## LSP features (WIP)

|Feature|LSP request|Description|
|---|---|---|
|`Diagnostic`|_textDocument/diagnostic_|Display error on invalid URLs, see [gemtext-specification](https://geminiprotocol.net/docs/gemtext-specification.gmi).|
|`Completion`|_textDocument/completion_|Type <kbd>?</kbd> in the first column to trigger completions.|
|`Folding Range`|_textDocument/foldingRange_|Fold the _preformatted(```)_  sections.|
|`Goto Definition`|_textDocument/definition_|Navigate between local `.gmi` files.|
|`Semantic Tokens`|_textDocument/semanticTokens/full_|Additional highlight support.|
