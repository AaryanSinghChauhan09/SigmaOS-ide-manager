use sigmaos_ide_manager::{Ide, IdeManager, IdeType, Template};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/ide-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/ide-manager.json"))
}

fn parse_kind(s: &str) -> IdeType {
    match s {
        "vscode" => IdeType::VsCode,
        "vim" => IdeType::Vim,
        "neovim" => IdeType::Neovim,
        "emacs" => IdeType::Emacs,
        "jetbrains" => IdeType::Jetbrains,
        "sublime" => IdeType::Sublime,
        "atom" => IdeType::Atom,
        _ => IdeType::Other,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: add-ide, remove-ide, list-ides, set-default, add-template, remove-template, set-association, path");
        process::exit(1);
    }

    let mut mgr = IdeManager::new(state_path())?;

    match args[1].as_str() {
        "add-ide" => {
            if args.len() < 5 {
                eprintln!("Usage: {} add-ide <id> <name> <path> [kind]", args[0]);
                process::exit(1);
            }
            let ide = Ide {
                id: args[2].clone(),
                kind: parse_kind(args.get(5).unwrap_or(&"other".to_string())),
                name: args[3].clone(),
                path: PathBuf::from(&args[4]),
                enabled: true,
                config_dir: None,
            };
            mgr.add_ide(ide);
            mgr.save()?;
            println!("IDE added");
        }
        "remove-ide" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-ide <id>", args[0]);
                process::exit(1);
            }
            mgr.remove_ide(&args[2])?;
            mgr.save()?;
            println!("IDE removed");
        }
        "list-ides" => {
            for i in mgr.ides.values() {
                println!(
                    "{} {} - {:?} - enabled: {}",
                    i.id, i.name, i.kind, i.enabled
                );
            }
        }
        "set-default" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-default <id>", args[0]);
                process::exit(1);
            }
            mgr.set_default_ide(&args[2])?;
            mgr.save()?;
            println!("Default IDE set");
        }
        "add-template" => {
            if args.len() < 6 {
                eprintln!(
                    "Usage: {} add-template <id> <name> <language> <path>",
                    args[0]
                );
                process::exit(1);
            }
            mgr.add_template(Template {
                id: args[2].clone(),
                name: args[3].clone(),
                language: args[4].clone(),
                path: PathBuf::from(&args[5]),
            });
            mgr.save()?;
            println!("Template added");
        }
        "remove-template" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-template <id>", args[0]);
                process::exit(1);
            }
            mgr.remove_template(&args[2]);
            mgr.save()?;
            println!("Template removed");
        }
        "set-association" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-association <extension> <ide-id>", args[0]);
                process::exit(1);
            }
            mgr.set_file_association(args[2].clone(), args[3].clone());
            mgr.save()?;
            println!("File association set");
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
