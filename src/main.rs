#![forbid(unsafe_code)]
//! sigmaos-skills — agent skills registry manager for SigmaOS.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn skills_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(d) = env::var_os("SIGMAOS_SKILLS_DIR") {
        dirs.push(PathBuf::from(d));
    }
    if let Some(home) = env::var_os("HOME") {
        let h = PathBuf::from(home);
        dirs.push(h.join(".config/sigmaos/skills"));
        dirs.push(h.join(".agents/skills"));
        dirs.push(h.join(".claude/skills"));
    }
    dirs
}

fn list_skills() -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for d in skills_dirs() {
        if let Ok(rd) = fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                let is_skill = p.join("SKILL.md").is_file() || p.is_dir();
                if is_skill {
                    if let Some(n) = p.file_name().and_then(|s| s.to_str()) {
                        out.push((n.to_string(), p));
                    }
                }
            }
        }
    }
    out.sort();
    out
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-skills <command> [args]");
    eprintln!("commands:");
    eprintln!("  list                 list installed skills");
    eprintln!("  install <path>       symlink a skill dir into the SigmaOS skills dir");
    eprintln!("  remove <name>        remove a skill link");
    eprintln!("  status               show skills directories and count");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let code = match args[0].as_str() {
        "list" => {
            let skills = list_skills();
            if skills.is_empty() {
                println!("no skills found");
            }
            for (n, p) in skills {
                println!("  {n}  {}", p.display());
            }
            0
        }
        "install" => {
            let Some(src) = args.get(1) else {
                eprintln!("sigmaos-skills: missing path");
                exit(2);
            };
            let src_path = PathBuf::from(src);
            if !src_path.is_dir() {
                eprintln!("sigmaos-skills: not a directory: {src}");
                exit(1);
            }
            let name = src_path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "skill".into());
            let dest_dir = env::var_os("SIGMAOS_SKILLS_DIR")
                .map(PathBuf::from)
                .or_else(|| {
                    env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/sigmaos/skills"))
                })
                .unwrap_or_else(|| PathBuf::from("skills"));
            let dest = dest_dir.join(&name);
            fs::create_dir_all(&dest_dir).unwrap_or_else(|e| {
                eprintln!("sigmaos-skills: {e}");
                exit(1);
            });
            #[cfg(unix)]
            match std::os::unix::fs::symlink(&src_path, &dest) {
                Ok(()) => {
                    println!("installed {name} -> {}", src_path.display());
                    0
                }
                Err(e) => {
                    eprintln!("sigmaos-skills: {e}");
                    1
                }
            }
            #[cfg(not(unix))]
            {
                eprintln!("sigmaos-skills: symlinks require unix");
                1
            }
        }
        "remove" => {
            let Some(name) = args.get(1) else {
                eprintln!("sigmaos-skills: missing name");
                exit(2);
            };
            let mut removed = false;
            for d in skills_dirs() {
                let p = d.join(name);
                if p.symlink_metadata().is_ok() {
                    let _ = fs::remove_file(&p);
                    println!("removed {name}");
                    removed = true;
                }
            }
            if !removed {
                eprintln!("sigmaos-skills: skill not found: {name}");
                1
            } else {
                0
            }
        }
        "status" => {
            for d in skills_dirs() {
                println!("  {}", d.display());
            }
            println!("skills: {}", list_skills().len());
            0
        }
        other => {
            eprintln!("sigmaos-skills: unknown command: {other}");
            usage();
        }
    };
    exit(code);
}
