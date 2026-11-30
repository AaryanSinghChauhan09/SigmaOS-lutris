//! sigmaos-lutris — SigmaOS game library CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_lutris::LutrisManager`.
//! Games persist as JSON under `$XDG_STATE_HOME/sigmaos/lutris.json`.

use sigmaos_lutris::{LutrisGame, LutrisManager, Runner};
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
    base.join("sigmaos/lutris.json")
}

fn load() -> Vec<LutrisGame> {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<LutrisGame>>(&t).ok())
        .unwrap_or_default()
}

fn save(games: &[LutrisGame]) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(games).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn manager(games: &[LutrisGame]) -> LutrisManager {
    let mut m = LutrisManager::new();
    for g in games {
        m.add_game(g.clone());
    }
    m
}

fn parse_runner(s: &str) -> Result<Runner, String> {
    match s.to_lowercase().as_str() {
        "wine" => Ok(Runner::Wine),
        "steam" => Ok(Runner::Steam),
        "native" => Ok(Runner::Native),
        "dosbox" => Ok(Runner::DOSBox),
        other => Err(format!("unknown runner '{other}'")),
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-lutris <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <slug> <name> <runner> <install-dir>");
    eprintln!("  remove <slug>");
    eprintln!("  playtime <slug> <minutes>");
    eprintln!("  list");
    eprintln!("  get <slug>");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut games = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() != 5 {
                    return Err(
                        "usage: sigmaos-lutris add <slug> <name> <runner> <install-dir>".into(),
                    );
                }
                let g = LutrisGame::new(&args[1], &args[2], parse_runner(&args[3])?, &args[4]);
                let _ = manager(&games).get_game(&args[1]); // duplicate ok: upsert semantics
                games.retain(|x| x.slug != g.slug);
                games.push(g);
                save(&games)?;
                println!("added game '{}'", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-lutris remove <slug>".into());
                }
                let m = manager(&games);
                m.get_game(&args[1]).map_err(|e| e.to_string())?;
                games.retain(|g| g.slug != args[1]);
                save(&games)?;
                println!("removed '{}'", args[1]);
            }
            "playtime" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-lutris playtime <slug> <minutes>".into());
                }
                let mins: u64 = args[2].parse().map_err(|_| "invalid minutes".to_string())?;
                let g = games
                    .iter_mut()
                    .find(|g| g.slug == args[1])
                    .ok_or_else(|| format!("game '{}' not found", args[1]))?;
                g.add_playtime(mins);
                save(&games)?;
                println!("'{}' playtime +{}min", args[1], mins);
            }
            "list" => {
                for g in manager(&games).list_games() {
                    println!(
                        "{} [{}] {} ({}min)",
                        g.slug,
                        g.runner.as_str(),
                        g.name,
                        g.playtime_minutes
                    );
                }
                if games.is_empty() {
                    println!("(no games)");
                }
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-lutris get <slug>".into());
                }
                let m = manager(&games);
                let g = m.get_game(&args[1]).map_err(|e| e.to_string())?.clone();
                println!("slug: {}", g.slug);
                println!("name: {}", g.name);
                println!("runner: {}", g.runner.as_str());
                println!("install_dir: {}", g.install_dir);
                println!("playtime_minutes: {}", g.playtime_minutes);
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-lutris: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
