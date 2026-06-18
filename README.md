# Razor for Zed

Razor/Blazor (`.cshtml`, `.razor`) support for [Zed](https://zed.dev) with syntax highlighting and LSP integration.

## Features

- Syntax highlighting for Razor directives, embedded C#, and HTML (via injection)
- Two language server options: **Roslyn** (auto-downloaded) and **csharp-ls** (lightweight alternative)
- Completions, diagnostics, go-to-definition, inlay hints
- Bracket matching, indentation, document outline

## Requirements

- **HTML extension** — install Zed's built-in HTML extension for full HTML highlighting within Razor files
- **.NET SDK** — required for csharp-ls; also needed for Roslyn on the `any` platform fallback

## Installation

Install as a dev extension:

```sh
git clone https://github.com/cwhittl/zed-razor
# Zed > Extensions > Install Dev Extension > select the cloned directory
```

To build from source (requires the `wasm32-wasip1` Rust target):

```sh
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
```

## Language Servers

Both servers are enabled by default. Disable one in your Zed `settings.json`:

```json
{
  "languages": {
    "Razor": {
      "language_servers": ["roslyn", "!csharp-ls"]
    }
  }
}
```

### Roslyn (auto-downloaded)

Microsoft's official language server with Razor co-hosting (since v5.8.0-1.26262.10). The extension automatically downloads the latest version from [nuget.org](https://www.nuget.org/packages/roslyn-language-server). For builds matching VS Code, install manually from the [Azure DevOps feed](https://dev.azure.com/azure-public/vside/_artifacts/feed/vs-impl/NuGet/roslyn-language-server.linux-x64) and set `binary.path`.

### csharp-ls

[csharp-ls](https://github.com/razzmatazz/csharp-language-server) is a community-built, MIT-licensed server. Lighter weight, supports older .NET SDKs (.NET Framework 4.8, .NET Core 3). Must be installed separately:

```sh
dotnet tool install --global csharp-ls
```

Razor support is enabled automatically by the extension.

## Configuration

Both servers can be configured under `lsp` in your Zed `settings.json`. You can also override the binary path for either server.

```json
{
  "lsp": {
    "roslyn": {
      "binary": {
        "path": "/custom/path/to/roslyn-language-server",
        "arguments": ["--stdio"]
      },
      "settings": {
        "csharp|inlay_hints": {
          "csharp_enable_inlay_hints_for_types": true
        },
        "csharp|background_analysis": {
          "dotnet_analyzer_diagnostics_scope": "fullSolution"
        }
      }
    },
    "csharp-ls": {
      "settings": {
        "csharp": {
          "analyzersEnabled": true
        }
      }
    }
  }
}
```

## Grammar

Uses [tree-sitter-razor](https://github.com/tris203/tree-sitter-razor) by tris203.

## License

MIT
