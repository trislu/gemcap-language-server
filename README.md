# 💊 gemcap-language-server

## You don't need this, unless 👇

- You want *LSP* to write [gemini](https://geminiprotocol.net/docs/) capsules, 🤡 like me.
- You want to experience developing *LSP*💩 for editors.

## If you really 🗿

### Supported clients

```bash
# tree -L 1 clients/
clients/
└── vscode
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
