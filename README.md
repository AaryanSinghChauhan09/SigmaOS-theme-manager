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

## See Also

- [SigmaOS-desktop-theme](https://github.com/AaryanSinghChauhan09/SigmaOS-desktop-theme)
- [SigmaOS-gtk-settings](https://github.com/AaryanSinghChauhan09/SigmaOS-gtk-settings)
- [SigmaOS-icon-theme](https://github.com/AaryanSinghChauhan09/SigmaOS-icon-theme)
