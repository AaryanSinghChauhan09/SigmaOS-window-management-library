//! sigmaos-window-rules — SigmaOS window rule engine CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_window_management_library::RuleEngine`.
//! Persists to `$XDG_STATE_HOME/sigmaos/window-rules.json`.

use sigmaos_window_management_library::{RuleEngine, WindowRule};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/window-rules.json")
}

fn load() -> RuleEngine {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(e) = RuleEngine::from_json(&text) {
                return e;
            }
        }
    }
    RuleEngine::new()
}

fn save(e: &RuleEngine) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    fs::write(&path, e.to_json().map_err(|e| e.to_string())?)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-window-rules <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <id> <class-match> [--title <substr>] [--workspace <n>] [--float] [--tile] [--layout <name>] [--priority <n>]");
    eprintln!("  remove <id>");
    eprintln!("  list");
    eprintln!("  get <id>");
    eprintln!("  match <class> [title]");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 3 {
                    return Err(
                        "usage: sigmaos-window-rules add <id> <class-match> [options]".into(),
                    );
                }
                let mut rule = WindowRule::new(&args[1], &args[2]).map_err(|e| e.to_string())?;
                let mut i = 3;
                while i < args.len() {
                    match args[i].as_str() {
                        "--title" if i + 1 < args.len() => {
                            rule.title_match = Some(args[i + 1].clone());
                            i += 2;
                        }
                        "--workspace" if i + 1 < args.len() => {
                            rule.placement.workspace = args[i + 1].parse::<u32>().ok();
                            i += 2;
                        }
                        "--float" => {
                            rule.placement.floating = Some(true);
                            i += 1;
                        }
                        "--tile" => {
                            rule.placement.floating = Some(false);
                            i += 1;
                        }
                        "--layout" if i + 1 < args.len() => {
                            rule.placement.layout = Some(args[i + 1].clone());
                            i += 2;
                        }
                        "--priority" if i + 1 < args.len() => {
                            rule.priority = args[i + 1]
                                .parse::<i32>()
                                .map_err(|_| "bad priority".to_string())?;
                            i += 2;
                        }
                        other => return Err(format!("unknown flag: {other}")),
                    }
                }
                let mut e = load();
                e.add(rule).map_err(|e| e.to_string())?;
                save(&e)?;
                println!("rule '{}' added", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-window-rules remove <id>".into());
                }
                let mut e = load();
                e.remove(&args[1]).map_err(|e| e.to_string())?;
                save(&e)?;
                println!("rule '{}' removed", args[1]);
            }
            "list" => {
                let e = load();
                for id in e.ids() {
                    let r = e.get(id).map_err(|e| e.to_string())?;
                    let p: Vec<String> = [
                        r.placement.workspace.map(|w| format!("ws{w}")),
                        r.placement
                            .floating
                            .map(|f| if f { "float".into() } else { "tile".into() }),
                        r.placement.layout.clone(),
                    ]
                    .into_iter()
                    .flatten()
                    .collect();
                    println!(
                        "{} class={}{} prio={} {}",
                        id,
                        r.class_match,
                        r.title_match
                            .as_deref()
                            .map(|t| format!(" title~{t}"))
                            .unwrap_or_default(),
                        r.priority,
                        p.join(" ")
                    );
                }
                if e.ids().is_empty() {
                    println!("(no rules)");
                }
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-window-rules get <id>".into());
                }
                let r = load().get(&args[1]).map_err(|e| e.to_string())?.clone();
                println!("id: {}", r.id);
                println!("class_match: {}", r.class_match);
                println!(
                    "title_match: {}",
                    r.title_match.as_deref().unwrap_or("(none)")
                );
                println!("priority: {}", r.priority);
                let p = &r.placement;
                println!(
                    "placement: workspace={:?} floating={:?} layout={:?}",
                    p.workspace, p.floating, p.layout
                );
            }
            "match" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-window-rules match <class> [title]".into());
                }
                let title = args.get(2).map(String::as_str).unwrap_or("");
                match load().match_window(&args[1], title) {
                    Some(r) => println!("{}", r.id),
                    None => println!("(no match)"),
                }
            }
            "path" => println!("{}", state_path().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-window-rules: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
