//! Thin adapters for historical commands. Reads bypass the project source entirely.
use super::{Cli, Command};
use clap::Args;
use std::{
    fs,
    path::{Path, PathBuf},
};
use zoned::{simulation::*, *};
type Output = std::result::Result<String, Box<dyn std::error::Error>>;
#[derive(Args)]
pub struct Range {
    /// State after all events of this year
    #[arg(long, conflicts_with = "from")]
    pub year: Option<Year>,
    #[arg(long, requires = "to")]
    pub from: Option<Year>,
    #[arg(long, requires = "from")]
    to: Option<Year>,
    /// Positive sampling interval. The ending year is always included
    #[arg(long, requires = "from")]
    step: Option<u16>,
}
impl Range {
    pub fn limits(&self, h: &Archive) -> (Year, Year, u16) {
        let start = self.year.or(self.from).unwrap_or(h.current());
        (start, self.to.unwrap_or(start), self.step.unwrap_or(1))
    }
}
pub fn dispatch(cli: &Cli) -> Option<Output> {
    match &cli.command {
        Command::Simulate { .. }
        | Command::Timeline { .. }
        | Command::History { .. }
        | Command::Replay { .. }
        | Command::Analyze { .. }
        | Command::Diff { from: Some(_), .. }
        | Command::Inspect { year: Some(_), .. } => Some(run(cli)),
        Command::Render {
            range, output_dir, ..
        } if range.year.is_some() || range.from.is_some() || output_dir.is_some() => Some(run(cli)),
        _ => None,
    }
}
fn lines<'a>(events: impl IntoIterator<Item = &'a Applied>) -> String {
    events
        .into_iter()
        .map(|e| format!("{}  {}  [{}]", e.year, e.summary, e.id))
        .collect::<Vec<_>>()
        .join("\n")
}
fn count(n: usize, singular: &str) -> String {
    let suffix = if n == 1 {
        ""
    } else if singular == "business" {
        "es"
    } else {
        "s"
    };
    format!("{n} {singular}{suffix}")
}
fn run(cli: &Cli) -> Output {
    let root = &cli.project;
    if let Command::Simulate {
        until,
        years,
        dry_run,
        rebuild,
    } = &cli.command
    {
        let r = simulate(
            root,
            Run {
                until: *until,
                years: *years,
                dry_run: *dry_run,
                rebuild: *rebuild,
            },
        )?;
        let mode = if *dry_run {
            "Dry run"
        } else if *rebuild {
            "Rebuilt history"
        } else {
            "Committed"
        };
        return Ok(if cli.json {
            json(&r)
        } else {
            format!(
                "{mode} through {} · {} · {} · {}\nEntities +{} ~{} -{} · {}\n{}",
                r.end,
                count(r.years_advanced.into(), "year"),
                count(r.events_applied, "event"),
                count(r.snapshots.len(), "snapshot"),
                r.created,
                r.modified,
                r.removed,
                count(
                    r.policies
                        .iter()
                        .filter(|p| p.status != policy::Status::Pass)
                        .count()
                        + r.census.as_ref().map_or(0, |s| s
                            .findings
                            .iter()
                            .filter(|f| f.status == "fail")
                            .count()),
                    "final policy finding"
                ),
                r.fingerprint
            )
        });
    }
    let h = Archive::open(root)?;
    match &cli.command {
        Command::Replay { verify } => {
            if !verify {
                return Ok(snapshot(&h.replay(h.current())?));
            }
            let hash = h.verify()?;
            Ok(if cli.json {
                json(
                    &serde_json::json!({"verified":true,"fingerprint":hash,"year":h.current(),"events":h.timeline().len()}),
                )
            } else {
                format!(
                    "Verified {} events through {} · {hash}",
                    h.timeline().len(),
                    h.current()
                )
            })
        }
        Command::Timeline {
            from,
            to,
            kind,
            entity,
        } => {
            let (a, b) = (from.unwrap_or(h.start()), to.unwrap_or(h.current()));
            h.check(a)?;
            h.check(b)?;
            if a > b {
                return Err("expected from <= to".into());
            }
            let events: Vec<_> = h
                .timeline()
                .iter()
                .filter(|e| {
                    e.year >= a
                        && e.year <= b
                        && kind.as_ref().is_none_or(|k| *k == e.kind)
                        && entity
                            .as_ref()
                            .is_none_or(|id| e.affected.contains(&Id(id.clone())))
                })
                .collect();
            Ok(if cli.json {
                json(&events)
            } else {
                lines(events)
            })
        }
        Command::History { entity, year } => {
            let id = Id(entity.clone());
            let y = year.unwrap_or(h.current());
            if h.timeline()
                .iter()
                .any(|e| e.population.is_some() && e.affected.contains(&id))
            {
                h.check(y)?;
                let rows = population::history(h.timeline(), &id, y);
                if rows.is_empty() {
                    return Err("not born, arrived or formed by that year".into());
                }
                return Ok(if cli.json {
                    json(&rows)
                } else {
                    rows.iter()
                        .map(|e| {
                            format!(
                                "{} {} {} · {} → {} · {} {}",
                                e.year,
                                e.subject,
                                e.kind,
                                e.before.as_ref().map_or("–", |v| &v.0),
                                e.after.as_ref().map_or("–", |v| &v.0),
                                e.reason,
                                e.cause
                                    .iter()
                                    .map(ToString::to_string)
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                });
            }
            let v = h.history(&id, y)?;
            let relationships = population::history(h.timeline(), &id, y);
            if !relationships.is_empty() {
                if cli.json {
                    let mut record = serde_json::to_value(&v)?;
                    record["relationships"] = serde_json::to_value(relationships)?;
                    return Ok(json(&record));
                }
                return Ok(format!(
                    "{} · {:?} at end of {}\n{}\n{} population events · use --json for relationships",
                    v.id,
                    v.status,
                    v.as_of,
                    lines(v.events),
                    relationships.len()
                ));
            }
            Ok(if cli.json {
                json(&v)
            } else {
                format!(
                    "{} · {:?} at end of {}\n{}",
                    v.id,
                    v.status,
                    v.as_of,
                    lines(v.events)
                )
            })
        }
        Command::Inspect {
            year: Some(y),
            kind,
            id,
        } => {
            let city = h.state_at(*y)?;
            if let (Some(k), Some(id)) = (kind, id) {
                let e = city
                    .entities
                    .get(&Id(id.clone()))
                    .ok_or("entity absent at year end. Use history ID")?;
                if serde_json::to_value(e)?["type"] != k.as_str() {
                    return Err("wrong entity kind".into());
                }
                Ok(super::life::inspection(
                    &city,
                    &Id(id.clone()),
                    serde_json::to_value(e)?,
                ))
            } else {
                Ok(snapshot(&city))
            }
        }
        Command::Diff {
            from: Some(a),
            to: Some(b),
            ..
        } => Ok(json(&h.diff(*a, *b)?)),
        Command::Analyze { range, csv } => {
            let (a, b, step) = range.limits(&h);
            let mut rows = vec![];
            h.series(a, b, step, |y, c| {
                rows.push(Stats::measure(y, c));
                Ok(())
            })?;
            if cli.json {
                return Ok(if range.from.is_none() {
                    json(&rows[0])
                } else {
                    json(&rows)
                });
            }
            let mut out = if *csv {
                "year,buildings,businesses,streets,railways,districts,plazas,edges\n".to_owned()
            } else {
                String::new()
            };
            for s in rows {
                if *csv {
                    out += &format!(
                        "{},{},{},{},{},{},{},{}\n",
                        s.year,
                        s.buildings,
                        s.businesses,
                        s.streets,
                        s.railways,
                        s.districts,
                        s.plazas,
                        s.edges
                    )
                } else {
                    out += &format!(
                        "{} · {} · {} · {} · {} · {} · {}\n",
                        s.year,
                        count(s.buildings, "building"),
                        count(s.businesses, "business"),
                        count(s.streets, "street"),
                        count(s.railways, "railway"),
                        count(s.districts, "district"),
                        count(s.plazas, "plaza")
                    );
                    for p in s.policies {
                        out += &format!("{} {:?} · {}\n", p.policy.id, p.status, p.explanation)
                    }
                }
            }
            Ok(out.trim_end().into())
        }
        Command::Render {
            range,
            theme,
            output_dir,
            ..
        } => {
            let (a, b, step) = range.limits(&h);
            let theme = if theme == "light" {
                render::Theme::Light
            } else {
                render::Theme::Dark
            };
            let dir = directory(root, output_dir.as_deref())?;
            let mut files = vec![];
            h.series(a, b, step, |year, c| {
                let name = format!("{}-{year}.svg", c.city.id);
                fs::create_dir_all(&dir)?;
                let file = dir.join(&name);
                if file.is_symlink() {
                    return Err(Failure::Invalid("refusing symlink output".into()));
                }
                fs::write(&file, render::historical(c, theme, year))?;
                files.push(name);
                Ok(())
            })?;
            Ok(if cli.json {
                json(&files)
            } else {
                format!("{} in {}", count(files.len(), "sheet"), dir.display())
            })
        }
        _ => Err("invalid historical command".into()),
    }
}
fn directory(root: &Path, dir: Option<&Path>) -> std::io::Result<PathBuf> {
    let path = root.join(dir.unwrap_or(Path::new(".zoned/build/history")));
    let mut ancestor = path.as_path();
    while !ancestor.exists() {
        let Some(p) = ancestor.parent() else { break };
        ancestor = p;
    }
    if ancestor
        .canonicalize()?
        .starts_with(root.canonicalize()?.join(".zoned/simulation"))
    {
        return Err(std::io::Error::other(
            "choose an output directory outside simulation storage",
        ));
    }
    Ok(path)
}
