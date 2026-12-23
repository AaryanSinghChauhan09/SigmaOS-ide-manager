# SigmaOS-ide-manager

IDE and editor configuration for SigmaOS.

## Features

- **IDE Support**: VS Code, Vim, Neovim, Emacs, JetBrains, Sublime, Atom, and others
- **IDE Management**: Add, remove, list, enable/disable IDEs
- **Default IDE**: Set default editor/IDE
- **Project Templates**: Language-specific project templates
- **File Associations**: Associate file extensions with specific IDEs
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/ide-manager.json`

## CLI

```
sigmaos-ide-manager add-ide <id> <name> <path> [kind]
sigmaos-ide-manager remove-ide <id>
sigmaos-ide-manager list-ides
sigmaos-ide-manager set-default <id>
sigmaos-ide-manager add-template <id> <name> <language> <path>
sigmaos-ide-manager remove-template <id>
sigmaos-ide-manager set-association <extension> <ide-id>
sigmaos-ide-manager path
```

## Build & Test

```sh
cargo build
cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-vscode](https://github.com/AaryanSinghChauhan09/SigmaOS-vscode) — VS Code-compatible editor launcher — picks code/codium/vscodium/code-oss.
- [SigmaOS-neovim](https://github.com/AaryanSinghChauhan09/SigmaOS-neovim) — Neovim launcher with SigmaOS config-dir support.
