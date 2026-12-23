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
    Version,
    Init { directory: PathBuf },
}
fn run(cli: &Cli) -> Result<String, Box<dyn std::error::Error>> {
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
    let dir = root.join(".zoned/build");
    fs::create_dir_all(&dir)?;
    for (name, data) in artifacts(&c) {
        fs::write(dir.join(name), data)?
    }
    Ok(format!("{} entities in .zoned/build", c.entities.len()))
}
fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(msg) => {
            if cli.json {
                print!("{}", json(&serde_json::json!({"message":msg})))
            } else {
                println!("{msg}")
            }
            ExitCode::SUCCESS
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
