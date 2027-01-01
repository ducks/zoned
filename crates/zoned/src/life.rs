//! Read-only adapters. Explicit historical years always require an archive.
use super::{Cli, Command, Range};
use clap::Args;
use serde_json::json as obj;
use std::fs;
use zoned::{
    population::{self as life, Labor, State, Stats},
    simulation::{Archive, Year},
    *,
};
type Output = std::result::Result<String, Box<dyn std::error::Error>>;
#[derive(Args)]
pub struct Census {
    #[arg(value_parser=["citizens","households"])]
    list: Option<String>,
    #[command(flatten)]
    range: Range,
    #[arg(long, requires = "list")]
    unemployed: bool,
    #[arg(long, requires = "list")]
    unhoused: bool,
    #[arg(long, requires = "list")]
    unreachable: bool,
    #[arg(long, requires = "list")]
    workplace: Option<String>,
    #[arg(long, default_value_t = 25)]
    limit: usize,
    #[arg(long, default_value_t = 0)]
    offset: usize,
    #[arg(long,conflicts_with_all=["json","list"])]
    csv: bool,
}
fn census(v: &[Stats], csv: bool) -> String {
    let mut lines = vec![];
    if csv {
        lines.push("year,residents,households,unhoused,employed,seeking,within_target,births,deaths,immigration,emigration".into())
    }
    for s in v {
        lines.push(if csv {
            format!("{},{},{},{},{},{},{},{},{},{},{}",
                s.year,s.residents,s.households,s.unhoused,s.employed,s.seeking,
                s.within_target,s.flow.births,s.flow.deaths,s.flow.immigration,s.flow.emigration)
        }else{
            format!("{} · {} residents · {} households · {} unhoused · {} employed · {} seeking · {} within grocery target",
                s.year,s.residents,s.households,s.unhoused,s.employed,s.seeking,s.within_target)
        })
    }
    lines.join("\n")
}
pub fn dispatch(cli: &Cli) -> Option<Output> {
    match &cli.command {
        Command::Activity { .. }
        | Command::Commerce { .. }
        | Command::Population(_)
        | Command::Routine { .. }
        | Command::Explain { .. }
        | Command::Impact { .. } => Some(run(cli)),
        Command::Inspect { kind: Some(k), .. } if k == "citizen" || k == "household" => {
            Some(run(cli))
        }
        _ => None,
    }
}
fn run(cli: &Cli) -> Output {
    let root = &cli.project;
    let year = match &cli.command {
        Command::Commerce { range, .. } => range.year,
        Command::Population(q) => q.range.year,
        Command::Activity { year, .. }
        | Command::Explain { year, .. }
        | Command::Routine { year, .. }
        | Command::Inspect { year, .. } => *year,
        Command::Impact { event, from, to } => {
            let a = Archive::open(root)?;
            let (start, end) = if let Some(id) = event {
                let y = a
                    .timeline()
                    .iter()
                    .find(|e| e.id.0 == *id)
                    .ok_or("unknown event. See timeline")?
                    .year;
                (Year::try_from(i32::from(y.number()) - 1)?, y)
            } else {
                (from.ok_or("missing from")?, to.ok_or("missing to")?)
            };
            if start >= end {
                return Err("impact requires increasing years".into());
            }
            let before = a.state_at(start)?;
            let after = a.state_at(end)?;
            if after.population.is_none() {
                return Err("no census at target year".into());
            }
            let report = life::impact(before.population.as_ref(), after.population.as_ref());
            let causes: Vec<_> = a
                .timeline()
                .iter()
                .filter(|e| e.year > start && e.year <= end && e.population.is_none())
                .map(|e| &e.id)
                .collect();
            let linked: Vec<_> = a
                .timeline()
                .iter()
                .filter(|e| e.year > start && e.year <= end)
                .filter_map(|e| e.population.as_ref())
                .flat_map(|d| &d.events)
                .filter(|e| {
                    event
                        .as_ref()
                        .is_some_and(|key| e.cause.iter().any(|id| id.0 == *key))
                })
                .collect();
            return Ok(if cli.json {
                json(&obj!({"batch":causes,"linked":linked,"impact":report}))
            } else {
                format!(
                    "Annual changes ({start}, {end}] · {} municipal events\n{}",
                    causes.len(),
                    report.summary()
                )
            });
        }
        _ => unreachable!(),
    };
    let archive = if root.join(".zoned/simulation/manifest.json").try_exists()? {
        Some(Archive::open(root)?)
    } else {
        None
    };
    if let Command::Commerce { range, csv } = &cli.command
        && range.from.is_some()
    {
        let a = archive.as_ref().ok_or("run simulate first")?;
        let (from, to, step) = range.limits(a);
        let mut rows = vec![];
        a.series(from, to, step, |y, c| {
            if let Some(v) = c.population.as_ref().and_then(|p| p.commerce.as_ref()) {
                rows.push(v.report(y));
            }
            Ok(())
        })?;
        if rows.is_empty() {
            return Err("no Commerce accounts in range".into());
        }
        return Ok(commerce(&rows, *csv, cli.json, true));
    }
    if let Command::Population(q) = &cli.command
        && q.range.from.is_some()
    {
        if q.list.is_some() {
            return Err("choose a single year for a list".into());
        }
        let a = archive.as_ref().ok_or("run simulate first")?;
        let (from, to, step) = q.range.limits(a);
        let mut rows = vec![];
        a.series(from, to, step, |_, c| {
            if let Some(p) = &c.population {
                rows.push(p.stats())
            }
            Ok(())
        })?;
        if rows.is_empty() {
            return Err("no census in requested range".into());
        }
        return Ok(if cli.json {
            json(&rows)
        } else {
            census(&rows, q.csv)
        });
    }
    let c = if let Some(a) = archive.as_ref() {
        a.state_at(year.unwrap_or(a.current()))?
    } else {
        if year.is_some() {
            return Err("run simulate before historical inspection".into());
        }
        planning::preview(root, parse(&fs::read_to_string(root.join("Zoned.toml"))?)?)?
    };
    let p = c.population.as_ref().ok_or(
        "population disabled or census has not started. Check [population] reference_year",
    )?;
    let y = p.frame.year;
    match &cli.command {
        Command::Commerce { csv, .. } => {
            let a = p
                .commerce
                .as_ref()
                .ok_or("Commerce disabled. Add [commerce]")?;
            Ok(commerce(&[a.report(y)], *csv, cli.json, false))
        }
        Command::Population(q) => list(cli, q, p),
        Command::Activity { at, day, .. } => {
            let (hh, mm) = at.split_once(':').ok_or("expected HH:MM")?;
            let hour = hh.parse::<u32>()?;
            let minute = mm.parse::<u32>()?;
            if hour >= 24 || minute >= 60 || mm.len() != 2 {
                return Err("expected HH:MM".into());
            }
            let counts = p.activity(*day, hour * 3600 + minute * 60)?;
            Ok(json(&obj!({"year":y,"day":day,"at":at,"scheduled":counts})))
        }
        Command::Routine { citizen, day, .. } => {
            let mut week = p.week(&Id(citizen.clone()))?;
            week.retain(|v| day.is_none_or(|d| v.day == d));
            Ok(json(&week))
        }
        Command::Inspect {
            kind: Some(k),
            id: Some(h),
            ..
        } if k == "household" => {
            let group = p
                .households
                .get(&Id(h.clone()))
                .ok_or("household unknown or not formed yet")?;
            let mut v = obj!({"year":y,"id":h,"household":group});
            if let Some(a) = &p.commerce {
                let wages: Vec<_> = group
                    .members
                    .iter()
                    .filter_map(|m| {
                        let id = p.citizens[m].job.destination.as_ref()?;
                        Some(obj!({"worker":m,"employer":id,"cents":p.frame.jobs[id].annual_cents}))
                    })
                    .collect();
                v["commerce"] = obj!(a.households.get(&Id(h.clone())));
                v["wage_contributors"] = obj!(wages);
            }
            Ok(json(&v))
        }
        Command::Inspect { id: Some(id), .. } | Command::Explain { citizen: id, .. } => {
            let id = Id(id.clone());
            let x = p
                .citizens
                .get(&id)
                .ok_or("unknown citizen or not born/arrived by this year")?;
            let home = x.household.as_ref().and_then(|h| p.households.get(h));
            let events = archive
                .as_ref()
                .map(|a| life::history(a.timeline(), &id, y))
                .unwrap_or_default();
            let trace = if matches!(cli.command, Command::Explain { .. }) {
                Some(obj!({
                    "job":"Keep eligible jobs first. Minimize seconds + excess seconds - floor(annual_cents/10000) × income_weight for new jobs.",
                    "housing":"Incumbents, orders, displaced, then ascending seeded priority and smallest fit. Break ties by ID.",
                    "disruption":"See history for previous assignments",
                    "employment_queue_key":life::draw(p.frame.seed,&c.city.id,&id,y,"employment"),
                    "housing_queue_key":x.household.as_ref().map(|h|life::draw(
                        p.frame.seed,&c.city.id,h,home.and_then(|v|v.since).unwrap_or(y),"housing"))
                }))
            } else {
                None
            };
            if !cli.json && trace.is_none() {
                let site = |d: &life::Choice| {
                    d.destination.as_ref().map_or_else(
                        || d.reason.clone(),
                        |k| format!("{k} · {} s walking", d.seconds.unwrap_or_default()),
                    )
                };
                let residence = home.map_or_else(
                    || "inactive".into(),
                    |h| {
                        h.home.as_ref().map_or_else(
                            || h.housing_reason.clone(),
                            |u| format!("{} unit {}", u.building, u.slot),
                        )
                    },
                );
                let mut lines = vec![
                    format!("{} · {id} · {y}", x.name),
                    format!("Born {} · age {} · {:?}", x.born, x.age(y), x.status),
                    format!(
                        "Household {} · {residence}",
                        x.household.as_ref().map_or("–", |k| &k.0)
                    ),
                    format!("{:?} {}", x.labor, site(&x.job)),
                ];
                if let Some(h) = home {
                    lines.push(format!(
                        "Groceries {} · coffee {}",
                        site(&h.grocery),
                        site(&x.coffee)
                    ))
                }
                for e in &events[events.len().saturating_sub(4)..] {
                    lines.push(format!(
                        "{} {} {} {}",
                        e.year,
                        e.kind,
                        e.reason,
                        e.cause
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ))
                }
                return Ok(lines.join("\n"));
            }
            Ok(json(
                &obj!({"id":id,"year":y,"age":x.age(y),"citizen":x,"household":home,"rules":trace,"recent":&events[events.len().saturating_sub(8)..]}),
            ))
        }
        _ => unreachable!(),
    }
}
fn list(cli: &Cli, q: &Census, p: &State) -> Output {
    let Some(kind) = q.list.as_deref() else {
        return Ok(if cli.json {
            json(&p.stats())
        } else {
            census(&[p.stats()], q.csv)
        });
    };
    let matches = |h: &life::Household| {
        (!q.unhoused || h.home.is_none()) && (!q.unreachable || h.grocery.destination.is_none())
    };
    let rows: Vec<_> = if kind == "citizens" {
        p.residents()
            .filter(|(_,x)|{
                (!q.unemployed||x.labor==Labor::Seeking)
                &&q.workplace.as_ref().is_none_or(|w|x.job.destination.as_ref().is_some_and(|d|d.0==*w))
                &&x.household.as_ref().is_some_and(|h|matches(&p.households[h]))
            })
            .skip(q.offset).take(q.limit)
            .map(|(id,x)|obj!({"id":id,"name":x.name,"household":x.household,"labor":x.labor,"workplace":x.job.destination})).collect()
    } else {
        if q.unemployed || q.workplace.is_some() {
            return Err("use population citizens for employment filters".into());
        }
        p.active().filter(|(_,h)|matches(h)).skip(q.offset).take(q.limit).map(|(id,h)|obj!({"id":id,"members":h.members,"home":h.home,"grocery":h.grocery.destination})).collect()
    };
    Ok(json(&rows))
}

pub fn inspection(c: &City, id: &Id, mut v: serde_json::Value) -> String {
    if let Some(p) = &c.population
        && matches!(
            c.entities.get(id),
            Some(Entity::Building { .. } | Entity::Business(_))
        )
    {
        v["occupancy"] = obj!(p.occupancy(c, id));
        if let Some(a) = &p.commerce
            && matches!(c.entities.get(id), Some(Entity::Business(_)))
        {
            let customers: Vec<_> = a
                .households
                .iter()
                .filter(|(_, b)| b.store.as_ref() == Some(id))
                .map(|(id, _)| id)
                .collect();
            v["commerce"] = obj!({"payroll_cents":a.payroll.get(id).unwrap_or(&0),"grocer":a.grocers.get(id),"customers":customers});
        }
    }
    json(&v)
}

fn commerce(rows: &[life::commerce::Report], csv: bool, machine: bool, range: bool) -> String {
    if machine {
        return if range { json(&rows) } else { json(&rows[0]) };
    }
    if csv {
        // Reports contain only scalar counts, annual cents and a fixed units label.
        let mut lines = vec![];
        for r in rows {
            let row = obj!(r);
            let fields = row.as_object().expect("statement");
            if lines.is_empty() {
                lines.push(fields.keys().cloned().collect::<Vec<_>>().join(","));
            }
            lines.push(
                fields
                    .values()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        return lines.join("\n");
    }
    rows.iter().map(|r|format!("{} · {} buying households · {} unaffordable · {} without access · {} baskets · {} cents payroll · {} cents sales · {:+} cents grocery result · {} losses",r.year,r.buying,r.unaffordable,r.no_access,r.baskets,r.payroll,r.sales,r.result,r.losses)).collect::<Vec<_>>().join("\n")
}
