use clap::{Parser, Subcommand};
use std::{fs, path::PathBuf, process::ExitCode};
use zoned::{VERSION, artifacts, compile, json, parse};
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[arg(short = 'C', long, default_value = ".", global = true)]
    project: PathBuf,
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Check,
    Build,
    Validate,
    Version,
    Init { directory: PathBuf },
}
fn run(cli: &Cli, code: &mut ExitCode) -> Result<String, Box<dyn std::error::Error>> {
    let root = &cli.project;
    match &cli.command {
        Command::Version => return Ok(VERSION.into()),
        Command::Init { directory } => {
            let d = root.join(directory);
            fs::create_dir(&d)?;
            fs::write(
                d.join("Zoned.toml"),
                include_str!("../../../examples/minimal/Zoned.toml"),
            )?;
            return Ok("created Zoned.toml".into());
        }
        _ => (),
    }
    let file = root.join("Zoned.toml");
    let input = parse(&fs::read_to_string(&file).map_err(|e| format!("{} {e}", file.display()))?)?;
    if matches!(cli.command, Command::Check) {
        return Ok("configuration valid".into());
    }
    let c = compile(input)?;
    if matches!(cli.command, Command::Validate) {
        let reports = zoned::policy::evaluate(&c);
        if reports.iter().any(|r| r.blocks()) {
            *code = ExitCode::from(3);
        }
        return Ok(if cli.json {
            json(&reports)
        } else if reports.is_empty() {
            "No policies configured".into()
        } else {
            reports
                .iter()
                .map(|r| format!("{} {:?} · {}", r.policy.id, r.status, r.explanation))
                .collect::<Vec<_>>()
                .join("\n")
        });
    }
    let dir = root.join(".zoned/build");
    fs::create_dir_all(&dir)?;
    for (name, data) in artifacts(&c) {
        fs::write(dir.join(name), data)?
    }
    Ok(format!("{} entities in .zoned/build", c.entities.len()))
}
fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut code = ExitCode::SUCCESS;
    match run(&cli, &mut code) {
        Ok(msg) => {
            if cli.json && matches!(cli.command, Command::Validate) {
                print!("{msg}")
            } else if cli.json {
                print!("{}", json(&serde_json::json!({"message":msg})))
            } else {
                println!("{msg}")
            }
            code
        }
        Err(e) => {
            if cli.json {
                eprintln!("{}", serde_json::json!({"error":e.to_string()}))
            } else {
                eprintln!("{e}")
            }
            ExitCode::from(1)
        }
    }
}
