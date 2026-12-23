use clap::{Parser, Subcommand};
use std::{fs, path::PathBuf, process::ExitCode};
use zoned::planning;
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
    Plan,
    Apply {
        #[arg(long)]
        plan: String,
    },
    Diff {
        before: PathBuf,
        after: PathBuf,
    },
    Inspect {
        kind: String,
        id: String,
    },
    Build,
    Render {
        #[arg(long,default_value="svg",value_parser=["svg"])]
        format: String,
        #[arg(long,default_value="dark",value_parser=["dark","light"])]
        theme: String,
    },
    Validate,
    Version,
    Init {
        directory: PathBuf,
    },
}
fn run(cli: &Cli, code: &mut ExitCode) -> Result<String, Box<dyn std::error::Error>> {
    let root = &cli.project;
    match &cli.command {
        Command::Diff { before, after } => {
            return Ok(json(&planning::diff(
                Some(&fs::read_to_string(root.join(before))?),
                &fs::read_to_string(root.join(after))?,
            )?));
        }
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
    let input = parse(&fs::read_to_string(&file).map_err(|e| format!("{} {e}", file.display()))?)
        .map_err(|e| format!("{}\n{e}", file.display()))?;
    if matches!(cli.command, Command::Check) {
        return Ok("configuration valid".into());
    }
    let c = compile(input)?;
    if let Command::Render { theme, .. } = &cli.command {
        use zoned::render::{Theme, sheet};
        let file = root.join(".zoned/build");
        fs::create_dir_all(&file)?;
        let name = format!("map-{theme}.svg");
        fs::write(
            file.join(&name),
            sheet(
                &c,
                if theme == "light" {
                    Theme::Light
                } else {
                    Theme::Dark
                },
            ),
        )?;
        return Ok(format!(".zoned/build/{name}"));
    }
    if let Command::Inspect { kind, id } = &cli.command {
        let e = c
            .entities
            .get(&zoned::Id(id.clone()))
            .ok_or("unknown entity id")?;
        let v = serde_json::to_value(e)?;
        if v["type"] != kind.as_str() {
            return Err("wrong entity kind".into());
        }
        return Ok(json(&v));
    }
    if matches!(cli.command, Command::Plan) {
        let p = planning::plan(root, &c)?;
        if cli.json {
            return Ok(json(&p));
        }
        let ch = p.changes;
        let results = ch
            .accessibility
            .iter()
            .map(|(id, r)| format!("\n{id} {}", r["trend"]))
            .collect::<String>();
        return Ok(format!(
            "+{} -{} ~{}{}\nPlan {}",
            ch.added.len(),
            ch.removed.len(),
            ch.modified.len(),
            results,
            p.token
        ));
    }
    if matches!(cli.command, Command::Validate | Command::Apply { .. }) {
        let reports = zoned::policy::evaluate(&c);
        if reports.iter().any(|r| r.blocks()) {
            *code = ExitCode::from(3);
        } else if let Command::Apply { plan } = &cli.command {
            planning::apply(root, plan)?;
            return Ok(if cli.json {
                "{\"accepted\":true}".into()
            } else {
                "Accepted local state".into()
            });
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
            if cli.json
                && matches!(
                    cli.command,
                    Command::Validate
                        | Command::Apply { .. }
                        | Command::Plan
                        | Command::Diff { .. }
                        | Command::Inspect { .. }
                )
            {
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
