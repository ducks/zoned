//! Compare exported snapshots. State changes require a token binding both revisions.
use crate::*;
use serde_json::{Value, json as object};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

#[derive(Default, Debug, Serialize)]
pub struct Changes {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub population: Option<population::Impact>,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub modified: Vec<String>,
    pub geometry: Vec<String>,
    pub land_use: Vec<String>,
    pub services: Vec<String>,
    pub metadata: Vec<String>,
    pub accessibility: BTreeMap<String, Value>,
}
fn read(s: &str) -> Result<Value> {
    let v: Value = serde_json::from_str(s).map_err(|e| Error::Invalid(e.to_string()))?;
    if v["algorithm"] != ALGORITHM
        || !v["entities"].is_object()
        || !v["reports"].is_array()
        || !v["city"]["id"].is_string()
    {
        return Err(Error::Invalid(
            "expected a Zoned city.json for this algorithm".into(),
        ));
    }
    Ok(v)
}
fn summaries(v: &Value) -> BTreeMap<&str, &Value> {
    v["reports"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| Some((r["policy"]["id"].as_str()?, r)))
        .collect()
}
fn summary(v: &Value) -> Value {
    if v.is_null() {
        return Value::Null;
    }
    object!({"policy":v["policy"],"status":v["status"],"coverage_percent":v["coverage_percent"],"violating":v["violating"],"unreachable":v["unreachable"],"worst_reachable_seconds":v["worst_reachable_seconds"]})
}
fn trend(a: &Value, b: &Value) -> &'static str {
    if a.is_null() {
        return "added";
    }
    if b.is_null() {
        return "removed";
    }
    if a["status"] == "unevaluated" || b["status"] == "unevaluated" {
        return "unevaluated";
    }
    for key in ["coverage_percent", "worst_reachable_seconds"] {
        if let (Some(x), Some(y)) = (a[key].as_f64(), b[key].as_f64()) {
            if x < y {
                return if key == "coverage_percent" {
                    "improvement"
                } else {
                    "regression"
                };
            }
            if x > y {
                return if key == "coverage_percent" {
                    "regression"
                } else {
                    "improvement"
                };
            }
        }
    }
    "changed"
}
pub fn diff(before: Option<&str>, after: &str) -> Result<Changes> {
    let a = before
        .map(read)
        .transpose()?
        .unwrap_or_else(|| object!({"entities":{}}));
    let b = read(after)?;
    let mut out = Changes::default();
    if !a["population"].is_null() || !b["population"].is_null() {
        let decode = |v: &Value| -> Result<Option<population::State>> {
            if v["population"].is_null() {
                return Ok(None);
            }
            let city: City =
                serde_json::from_value(v.clone()).map_err(|e| Error::Invalid(e.to_string()))?;
            population::verify(&city)?;
            Ok(city.population)
        };
        out.population = Some(population::impact(
            decode(&a)?.as_ref(),
            decode(&b)?.as_ref(),
        ));
    }
    for k in ["boundary", "city", "walking_mm_s", "coordinates"] {
        if a[k] != b[k] {
            out.metadata.push(k.into())
        }
    }
    let left = a["entities"].as_object().unwrap();
    let right = b["entities"].as_object().unwrap();
    for id in left.keys().chain(right.keys()).collect::<BTreeSet<_>>() {
        let x = &a["entities"][id];
        let y = &b["entities"][id];
        if x == y {
            continue;
        }
        if x.is_null() {
            out.added.push(id.clone())
        } else if y.is_null() {
            out.removed.push(id.clone())
        } else {
            out.modified.push(id.clone());
            if [
                "bounds", "from", "to", "center", "radius", "at", "min", "max", "level",
            ]
            .iter()
            .any(|k| x[k] != y[k])
            {
                out.geometry.push(id.clone())
            }
        }
        if x["type"] != y["type"]
            || x["reserved_by"] != y["reserved_by"]
            || x["kind"] != y["kind"]
            || x["zoning"] != y["zoning"]
            || x["profile"]["use"] != y["profile"]["use"]
        {
            out.land_use.push(id.clone())
        }
        if x["type"] == "business" || y["type"] == "business" {
            out.services.push(id.clone())
        }
    }
    let old = summaries(&a);
    let new = summaries(&b);
    for id in old.keys().chain(new.keys()).collect::<BTreeSet<_>>() {
        let x = old.get(id).copied().unwrap_or(&Value::Null);
        let y = new.get(id).copied().unwrap_or(&Value::Null);
        if x == y {
            continue;
        }
        let changed: BTreeSet<_> = [x, y]
            .into_iter()
            .filter_map(|v| v["distances_mm"].as_object())
            .flat_map(|m| m.keys())
            .filter(|k| x["distances_mm"].get(k) != y["distances_mm"].get(k))
            .collect();
        out.accessibility.insert(id.to_string(),object!({"trend":trend(x,y),"before":summary(x),"after":summary(y),"changed_origins":changed}));
    }
    Ok(out)
}

#[derive(Serialize)]
pub struct Plan {
    pub token: String,
    pub changes: Changes,
}
type FileResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn accepted(root: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(root.join(".zoned/state.json")) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
fn proposal(before: Option<&str>, after: &str) -> Result<Plan> {
    let changes = diff(before, after)?;
    let mut hash = blake3::Hasher::new();
    hash.update(VERSION.as_bytes())
        .update(&[0])
        .update(before.unwrap_or_default().as_bytes())
        .update(&[0])
        .update(after.as_bytes());
    Ok(Plan {
        token: hash.finalize().to_string(),
        changes,
    })
}
pub fn plan(root: &Path, c: &City) -> FileResult<Plan> {
    let mut plan = proposal(accepted(root)?.as_deref(), &snapshot(c))?;
    if c.population.is_some() {
        let cfg = parse(&fs::read_to_string(root.join("Zoned.toml"))?)?;
        let mut h = blake3::Hasher::new();
        h.update(plan.token.as_bytes());
        h.update(&serde_json::to_vec(&(&cfg.0, &cfg.0.simulation))?);
        if cfg.0.simulation.is_some() {
            h.update(&serde_json::to_vec(&simulation::load_schedule(
                root, &cfg,
            )?)?);
            let m = root.join(".zoned/simulation/manifest.json");
            if m.try_exists()? {
                h.update(&fs::read(m)?);
            }
        }
        plan.token = h.finalize().to_string();
    }
    Ok(plan)
}
pub fn apply(root: &Path, token: &str) -> FileResult<()> {
    let dir = root.join(".zoned");
    fs::create_dir_all(&dir)?;
    let lock = File::options()
        .create(true)
        .append(true)
        .open(dir.join("apply.lock"))?;
    lock.try_lock()?;
    let config = parse(&fs::read_to_string(root.join("Zoned.toml"))?)?;
    let _guard = if config.0.population.is_some() && config.0.simulation.is_some() {
        fs::create_dir_all(dir.join("simulation"))?;
        let f = File::options()
            .append(true)
            .create(true)
            .open(dir.join("simulation/writer.lock"))?;
        f.try_lock()?;
        Some(f)
    } else {
        None
    };
    let c = preview(root, config)?;
    if c.population
        .as_ref()
        .is_some_and(|p| p.stats().findings.iter().any(|f| f.blocks))
        || policy::evaluate(&c).iter().any(|r| r.blocks())
    {
        return Err("policy prevents acceptance".into());
    }
    let after = snapshot(&c);
    let before = accepted(root)?;
    if plan(root, &c)?.token != token {
        return Err("stale plan, run zoned plan again".into());
    }
    if before.as_deref() == Some(&after) {
        return Ok(());
    }
    let state = dir.join("state.json");
    if let Some(old) = before {
        let backup = dir.join(format!("state-{}.json", blake3::hash(old.as_bytes())));
        if backup.exists() {
            if fs::read_to_string(&backup)? != old {
                return Err("state backup mismatch".into());
            }
        } else {
            write_new(&backup, &old)?
        }
    }
    let tmp = dir.join(format!(".state-{token}-{}", std::process::id()));
    write_new(&tmp, &after)?;
    fs::rename(tmp, state)?;
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(())
}
fn write_new(path: &Path, data: &str) -> io::Result<()> {
    let mut f = File::create_new(path)?;
    f.write_all(data.as_bytes())?;
    f.sync_all()
}

/// A temporal population proposal is evaluated from source at its declared horizon.
pub fn preview(root: &Path, config: Config) -> simulation::SimResult<City> {
    if config.0.population.is_some()
        && let Some(settings) = &config.0.simulation
    {
        let end = settings.end_year.ok_or_else(|| {
            simulation::Failure::Invalid("set simulation.end_year for population proposals".into())
        })?;
        let events = simulation::load_schedule(root, &config)?;
        let mut sim = simulation::Simulation::new(config, events)?;
        sim.advance_to(end)?;
        return Ok(sim.city().clone());
    }
    Ok(compile(config)?)
}
