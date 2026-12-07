use sigmaos_theme_manager::{Theme, ThemeManager, ThemeType};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/theme-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/theme-manager.json"))
}

fn parse_kind(s: &str) -> ThemeType {
    match s {
        "gtk" => ThemeType::Gtk,
        "icon" => ThemeType::Icon,
        "cursor" => ThemeType::Cursor,
        "color" => ThemeType::Color,
        _ => ThemeType::Gtk,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: add, remove, list, active, set-active, app-theme, path");
        process::exit(1);
    }

    let mut mgr = ThemeManager::new(state_path())?;

    match args[1].as_str() {
        "add" => {
            if args.len() < 6 {
                eprintln!("Usage: {} add <id> <name> <kind> <path>", args[0]);
                process::exit(1);
            }
            let theme = Theme {
                id: args[2].clone(),
                name: args[3].clone(),
                kind: parse_kind(&args[4]),
                description: String::new(),
                path: PathBuf::from(&args[5]),
                enabled: true,
                installed_at: chrono::Utc::now(),
            };
            mgr.add_theme(theme)?;
            mgr.save()?;
            println!("Theme added");
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            mgr.remove_theme(&args[2])?;
            mgr.save()?;
            println!("Theme removed");
        }
        "list" => {
            for t in mgr.themes.values() {
                println!(
                    "{} {} - {:?} - enabled: {}",
                    t.id, t.name, t.kind, t.enabled
                );
            }
        }
        "active" => {
            for (kind, id) in &mgr.active_themes {
                println!("{:?}: {}", kind, id);
            }
        }
        "set-active" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-active <kind> <theme-id>", args[0]);
                process::exit(1);
            }
            mgr.set_active(parse_kind(&args[2]), &args[3])?;
            mgr.save()?;
            println!("Active theme set");
        }
        "app-theme" => {
            if args.len() < 4 {
                eprintln!("Usage: {} app-theme <app-id> <theme-id>", args[0]);
                process::exit(1);
            }
            mgr.set_app_theme(args[2].clone(), args[3].clone());
            mgr.save()?;
            println!("App theme set");
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
