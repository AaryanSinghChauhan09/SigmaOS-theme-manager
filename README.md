# SigmaOS-theme-manager

Desktop theme management for SigmaOS.

## Features

- **Theme Types**: GTK, icon, cursor, and color themes
- **Theme Management**: Add, remove, list, enable/disable themes
- **Active Themes**: Set active theme per type
- **Application Themes**: Per-application theme assignments
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/theme-manager.json`

## CLI

```
sigmaos-theme-manager add <id> <name> <kind> <path>
sigmaos-theme-manager remove <id>
sigmaos-theme-manager list
sigmaos-theme-manager active
sigmaos-theme-manager set-active <kind> <theme-id>
sigmaos-theme-manager app-theme <app-id> <theme-id>
sigmaos-theme-manager path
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

- [SigmaOS-theme](https://github.com/AaryanSinghChauhan09/SigmaOS-theme) — Theme manager: apply, list, and persist desktop themes (GTK, icons, cursors, Hyprland) — Theme manager: apply, list, and persist desktop themes (GTK, icons, cursors, Hyprland)
- [SigmaOS-settings](https://github.com/AaryanSinghChauhan09/SigmaOS-settings) — System settings management for display, network, sound, power, and appearance
- [SigmaOS-icon-themes](https://github.com/AaryanSinghChauhan09/SigmaOS-icon-themes) — SigmaOS-icon-themes CLI — freedesktop icon theme tool

## Depends on

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
