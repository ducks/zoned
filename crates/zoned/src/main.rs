mod life;
mod temporal;
use clap::{Parser, Subcommand};
use std::{fs, path::PathBuf, process::ExitCode};
use temporal::Range;
use zoned::planning;
use zoned::simulation::Year;
use zoned::{VERSION, artifacts, json, parse};
#[derive(Parser)]
#[command(
    version,
    about,
    after_help = "Exit codes   0 success, 1 input or operation error, 2 usage error, 3 blocking policy result"
)]
struct Cli {
    /// Resolve project files and relative command paths from this directory
    #[arg(short = 'C', long, default_value = ".", global = true)]
    project: PathBuf,
    /// Emit machine-readable command results
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Report a census or list matching residents and households
    Population(life::Census),
    /// Report annual household purchases and grocery accounts in cents
    Commerce {
        #[command(flatten)]
        range: Range,
        #[arg(long, conflicts_with = "json")]
        csv: bool,
    },
    /// Show a citizen's scored choices and allocation rules
    Explain {
        citizen: String,
        #[arg(long)]
        year: Option<Year>,
    },
    /// Expand a typical week, optionally filtering to Monday (1) through Sunday (7)
    Routine {
        citizen: String,
        #[arg(long)]
        year: Option<Year>,
        #[arg(long,value_parser=clap::value_parser!(u8).range(1..=7))]
        day: Option<u8>,
    },
    /// Count scheduled intentions at HH:MM on a representative weekday (Monday is 1)
    Activity {
        #[arg(long)]
        year: Option<Year>,
        #[arg(long)]
        day: u8,
        #[arg(long)]
        at: String,
    },
    /// Compare two censuses or the complete annual batch containing a named event
    Impact {
        #[arg(long,conflicts_with_all=["from","to"],required_unless_present="from")]
        event: Option<String>,
        #[arg(long, requires = "to")]
        from: Option<Year>,
        #[arg(long, requires = "from")]
        to: Option<Year>,
    },
    /// Advance annual history through an inclusive year or the configured end
    Simulate {
        #[arg(long, conflicts_with = "years")]
        until: Option<Year>,
        /// Number of additional years, counting the first year on a new run
        #[arg(long)]
        years: Option<u16>,
        /// Evaluate the entire request without writing any files
        #[arg(long)]
        dry_run: bool,
        /// Replace committed history only after a successful fresh simulation
        #[arg(long)]
        rebuild: bool,
    },
    /// List committed events in execution order, with inclusive year filters
    Timeline {
        #[arg(long)]
        from: Option<Year>,
        #[arg(long)]
        to: Option<Year>,
        #[arg(long = "type")]
        kind: Option<String>,
        #[arg(long)]
        entity: Option<String>,
    },
    /// Inspect direct and related events through the end of a year
    History {
        entity: String,
        #[arg(long)]
        year: Option<Year>,
    },
    /// Replay all committed events from genesis and check the state fingerprint
    Replay {
        /// Compare the replayed fingerprint with the committed one instead of printing the city
        #[arg(long)]
        verify: bool,
    },
    /// Measure the committed city at year end or sample an inclusive range
    Analyze {
        #[command(flatten)]
        range: Range,
        #[arg(long, conflicts_with = "json")]
        csv: bool,
    },
    /// Validate Zoned.toml without generating a settlement
    Check,
    /// Compare against accepted state and issue a review token
    Plan,
    /// Accept a reviewed local plan after validation, keeping a backup
    Apply {
        /// Token from zoned plan for this source and accepted state
        #[arg(long)]
        plan: String,
    },
    /// Compare two compiled city.json files
    Diff {
        #[arg(required_unless_present = "from", conflicts_with = "from")]
        before: Option<PathBuf>,
        #[arg(required_unless_present = "from", conflicts_with = "from")]
        after: Option<PathBuf>,
        #[arg(long, requires = "to")]
        from: Option<Year>,
        #[arg(long, requires = "from")]
        to: Option<Year>,
    },
    /// Show a compiled entity by kind and ID, including its parent links
    Inspect {
        #[arg(requires = "id", required_unless_present = "year")]
        kind: Option<String>,
        #[arg(requires = "kind")]
        id: Option<String>,
        #[arg(long)]
        year: Option<Year>,
    },
    /// Write disposable artifacts to .zoned/build without accepting state
    Build,
    /// Write a themed survey sheet to .zoned/build/map-THEME.svg
    Render {
        #[command(flatten)]
        range: Range,
        /// Write historical sheets here, relative to the project
        #[arg(long)]
        output_dir: Option<PathBuf>,
        #[arg(long,default_value="svg",value_parser=["svg"])]
        format: String,
        #[arg(long,default_value="dark",value_parser=["dark","light"])]
        theme: String,
    },
    /// Report walking policies and exit 3 on blocking results
    Validate,
    /// Print the compiler version
    Version,
    /// Create a new directory with a starter Zoned.toml
    Init { directory: PathBuf },
}
fn run(cli: &Cli, code: &mut ExitCode) -> Result<String, Box<dyn std::error::Error>> {
    let root = &cli.project;
    match &cli.command {
        Command::Diff {
            before: Some(before),
            after: Some(after),
            ..
        } => {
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
        zoned::simulation::load_schedule(root, &input)?;
        return Ok("configuration valid".into());
    }
    let c = planning::preview(root, input)?;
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
    if let Command::Inspect {
        kind: Some(kind),
        id: Some(id),
        ..
    } = &cli.command
    {
        let e = c
            .entities
            .get(&zoned::Id(id.clone()))
            .ok_or("unknown entity id")?;
        let v = serde_json::to_value(e)?;
        if v["type"] != kind.as_str() {
            return Err("wrong entity kind".into());
        }
        return Ok(life::inspection(&c, &zoned::Id(id.clone()), v));
    }
    if matches!(cli.command, Command::Plan) {
        let p = planning::plan(root, &c)?;
        if cli.json {
            return Ok(json(&p));
        }
        let ch = p.changes;
        let mut results = ch
            .accessibility
            .iter()
            .map(|(id, r)| format!("\n{id} {}", r["trend"]))
            .collect::<String>();
        if let Some(pop) = ch.population {
            results.push_str(&format!("\n{}", pop.summary()));
        }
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
        let findings = c.population.as_ref().map(|p| p.stats().findings);
        if findings
            .as_ref()
            .is_some_and(|v| v.iter().any(|f| f.blocks))
            || reports.iter().any(|r| r.blocks())
        {
            *code = ExitCode::from(3);
        } else if let Command::Apply { plan } = &cli.command {
            planning::apply(root, plan)?;
            return Ok(if cli.json {
                "{\"accepted\":true}".into()
            } else {
                "Accepted local state".into()
            });
        }
        if let Some(population) = findings {
            if cli.json {
                return Ok(json(
                    &serde_json::json!({"spatial":reports,"population":population}),
                ));
            }
            let mut lines: Vec<_> = reports
                .iter()
                .map(|r| format!("{} {:?} · {}", r.policy.id, r.status, r.explanation))
                .collect();
            lines.extend(population.iter().map(|v| {
                format!(
                    "{} {} · {:?} actual {} threshold {} · {} applicable · blocking {}",
                    v.policy.id,
                    v.status,
                    v.policy.kind,
                    v.actual
                        .map_or_else(|| "n/a".to_string(), |n| n.to_string()),
                    v.policy.threshold,
                    v.applicable,
                    v.blocks
                )
            }));
            return Ok(lines.join("\n"));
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
    let temporal = life::dispatch(&cli).or_else(|| temporal::dispatch(&cli));
    let raw = temporal.is_some();
    match temporal.unwrap_or_else(|| run(&cli, &mut code)) {
        Ok(msg) => {
            if cli.json
                && (raw
                    || matches!(
                        cli.command,
                        Command::Validate
                            | Command::Apply { .. }
                            | Command::Plan
                            | Command::Diff { .. }
                            | Command::Inspect { .. }
                    ))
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
