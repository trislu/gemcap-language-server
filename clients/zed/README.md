# Language support for `gemtext`

_This is a zed extension for [gemtext](https://geminiprotocol.net/docs/gemtext.gmi), via the [LSP(Language Server Protocol)](https://microsoft.github.io/language-server-protocol/)._

<p align="center">
  <img src="../../resources/screenshots/client-zed.png" alt="vscode" width="800">
</p>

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

## Language server features

> see <https://github.com/trislu/gemcap-language-server>
