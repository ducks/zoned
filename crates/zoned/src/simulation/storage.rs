//! Only the manifest rename publishes data. Immutable objects outside that manifest
//! are uncommitted or belong to older runs and are never discovered by scanning.
use super::*;
use std::{fs::File, io::Write, path::PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Object {
    year: Year,
    hash: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct Manifest {
    schema: u32,
    algorithm: u32,
    city: Id,
    start: Year,
    current: Year,
    tick: Tick,
    seed: u64,
    interval: u16,
    input: String,
    genesis: String,
    sequence: usize,
    events: Vec<Object>,
    snapshots: Vec<Object>,
    fingerprint: String,
}
#[derive(Serialize, Deserialize)]
struct Envelope {
    checksum: String,
    manifest: Manifest,
}
#[derive(Serialize, Deserialize)]
struct Checkpoint<T> {
    schema: u32,
    genesis: String,
    year: Year,
    sequence: usize,
    prefix: String,
    fingerprint: String,
    city: T,
}
fn bytes_hash(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_string()
}
fn object_path(dir: &Path, kind: &str, key: &str) -> PathBuf {
    dir.join(format!("{kind}-{key}.json"))
}
fn read<T: serde::de::DeserializeOwned>(dir: &Path, kind: &str, key: &str) -> SimResult<T> {
    if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Failure::Corrupt(format!("bad {kind} hash")));
    }
    let bytes = fs::read(object_path(dir, kind, key))
        .map_err(|e| Failure::Corrupt(format!("{kind} {key} · {e}")))?;
    if bytes_hash(&bytes) != key {
        return Err(Failure::Corrupt(format!("{kind} checksum mismatch {key}")));
    }
    Ok(serde_json::from_slice(&bytes)?)
}
fn sync(dir: &Path) -> SimResult<()> {
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(())
}
fn atomic(dir: &Path, path: &Path, bytes: &[u8]) -> SimResult<()> {
    // A single writer owns this scratch name. An interrupted write is never referenced.
    let tmp = dir.join(".pending");
    let mut file = File::create(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, path)?;
    Ok(())
}
fn put(dir: &Path, kind: &str, data: &impl Serialize, dry: bool) -> SimResult<String> {
    let bytes = serde_json::to_vec(data)?;
    let hash = bytes_hash(&bytes);
    if !dry {
        let path = object_path(dir, kind, &hash);
        if !path.try_exists()? || fs::read(&path)? != bytes {
            atomic(dir, &path, &bytes)?
        }
    }
    Ok(hash)
}
/// Loaded committed history. Queries never open configuration or take a write lock.
pub struct Archive {
    dir: PathBuf,
    meta: Manifest,
    genesis: City,
    log: Vec<Applied>,
    prefixes: Vec<String>,
}
impl Archive {
    pub fn open(root: &Path) -> SimResult<Self> {
        let dir = root.join(".zoned/simulation");
        let envelope: Envelope =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).map_err(|e| {
                Invalid(format!(
                    "cannot read simulation manifest · {e}. Run simulate first"
                ))
            })?)?;
        let m = envelope.manifest;
        if m.schema != SCHEMA
            || m.algorithm != ALGORITHM
            || m.current < m.start
            || digest(&m) != envelope.checksum
        {
            return Err(Failure::Corrupt(
                "incompatible or damaged simulation manifest".into(),
            ));
        }
        let genesis: City = read(&dir, "genesis", &m.genesis)?;
        if genesis.city.id != m.city || genesis.algorithm != m.algorithm {
            return Err(Failure::Corrupt("genesis mismatch".into()));
        }
        let mut log = vec![];
        let mut ids = BTreeSet::new();
        let mut prefixes = vec![m.genesis.clone()];
        let mut last = None;
        for obj in &m.events {
            let batch: Vec<Applied> = read(&dir, "events", &obj.hash)?;
            if batch.is_empty()
                || obj.year < m.start
                || obj.year > m.current
                || last.is_some_and(|y| y >= obj.year)
            {
                return Err(Failure::Corrupt(format!(
                    "invalid event boundary {}",
                    obj.year
                )));
            }
            last = Some(obj.year);
            let mut previous = None;
            for e in batch {
                if e.population.as_ref().is_some_and(|d| {
                    d.updates.frame.model != population::MODEL || d.updates.frame.year != e.year
                }) || e.schema != SCHEMA
                    || e.year != obj.year
                    || e.sequence != log.len() as u64 + 1
                    || !ids.insert(e.id.clone())
                    || previous
                        .as_ref()
                        .is_some_and(|p| p >= &(e.priority, e.id.clone()))
                {
                    return Err(Failure::Corrupt(format!(
                        "invalid schema, order or sequence at {}",
                        e.id
                    )));
                }
                previous = Some((e.priority, e.id.clone()));
                prefixes.push(digest(&(&prefixes[log.len()], &e)));
                log.push(e);
            }
        }
        if log.len() != m.sequence {
            return Err(Failure::Corrupt("committed sequence mismatch".into()));
        }
        // Audit each Commerce posting before making the archive available.
        // Structural and census deltas suffice here. Deep route checks belong to verify.
        if log.iter().any(|e| {
            e.population
                .as_ref()
                .is_some_and(|d| d.updates.commerce.is_some())
        }) {
            let mut city = genesis.clone();
            for e in &log {
                e.apply(&mut city)?;
                if let Some(d) = &e.population {
                    population::verify_state(
                        &city,
                        city.population.as_ref().ok_or_else(|| {
                            Failure::Corrupt(format!("missing census {}", d.updates.frame.year))
                        })?,
                        false,
                    )?;
                }
            }
        }
        Ok(Self {
            dir,
            meta: m,
            genesis,
            log,
            prefixes,
        })
    }
    pub fn current(&self) -> Year {
        self.meta.current
    }
    pub fn start(&self) -> Year {
        self.meta.start
    }
    pub fn genesis(&self) -> &City {
        &self.genesis
    }
    pub fn timeline(&self) -> &[Applied] {
        &self.log
    }
    pub fn check(&self, y: Year) -> SimResult<()> {
        if y < self.start() || y > self.current() {
            return Err(Invalid(format!(
                "{y} outside committed history {}–{}",
                self.start(),
                self.current()
            )));
        }
        Ok(())
    }
    fn cached(&self, obj: &Object) -> SimResult<City> {
        let cp: Checkpoint<City> = read(&self.dir, "snapshot", &obj.hash)?;
        if cp.schema != SCHEMA
            || cp.year != obj.year
            || cp.genesis != self.meta.genesis
            || cp.sequence != self.log.partition_point(|e| e.year <= obj.year)
            || cp.prefix != self.prefixes[cp.sequence]
            || cp.fingerprint != fingerprint(cp.year, &cp.city)
        {
            return Err(Failure::Corrupt("incompatible snapshot".into()));
        }
        if cp
            .city
            .population
            .as_ref()
            .is_some_and(|p| p.frame.year != cp.year)
        {
            return Err(Failure::Corrupt("wrong census year".into()));
        }
        population::verify(&cp.city)?;
        Ok(cp.city)
    }
    pub fn state_at(&self, y: Year) -> SimResult<City> {
        self.check(y)?;
        for obj in self.meta.snapshots.iter().rev().filter(|o| o.year <= y) {
            match self.cached(obj) {
                Ok(mut c) => {
                    self.advance_view(&mut c, obj.year, y)?;
                    return Ok(c);
                }
                Err(e) => eprintln!("Skipping snapshot {} · {e}", obj.year),
            }
        }
        self.replay(y)
    }
    pub fn replay(&self, y: Year) -> SimResult<City> {
        self.check(y)?;
        engine::from_genesis(&self.genesis, &self.log, y)
    }
    fn advance_view(&self, c: &mut City, from: Year, to: Year) -> SimResult<()> {
        engine::forward(
            c,
            &self.log[self.log.partition_point(|e| e.year <= from)
                ..self.log.partition_point(|e| e.year <= to)],
        )
    }
    /// Stream frames in time order, including a final partial step.
    pub fn series(
        &self,
        from: Year,
        to: Year,
        step: u16,
        mut visit: impl FnMut(Year, &City) -> SimResult<()>,
    ) -> SimResult<()> {
        self.check(from)?;
        self.check(to)?;
        if to < from || step == 0 {
            return Err(Invalid("expected from <= to and a positive step".into()));
        }
        let mut y = from;
        let mut c = self.state_at(y)?;
        loop {
            visit(y, &c)?;
            if y == to {
                break;
            }
            let next = y.advance(step.min(to.0 - y.0))?;
            self.advance_view(&mut c, y, next)?;
            y = next;
        }
        Ok(())
    }
    /// Verify independent replay, without relying on any cached state.
    pub fn verify(&self) -> SimResult<String> {
        let mut city = self.genesis.clone();
        for batch in self.log.chunk_by(|a, b| a.year == b.year) {
            engine::forward(&mut city, batch)?;
            if let Some(p) = &city.population {
                let batch_year = batch[0].year;
                if p.frame.year != batch_year || batch.last().is_none_or(|e| e.population.is_none())
                {
                    return Err(Failure::Corrupt(format!("missing Life tick {batch_year}")));
                }
            }
            population::verify(&city)?;
        }
        let hash = fingerprint(self.current(), &city);
        if hash != self.meta.fingerprint {
            return Err(Failure::Corrupt(
                "replayed state fingerprint differs from manifest".into(),
            ));
        }
        Ok(hash)
    }
}
#[derive(Default)]
pub struct Run {
    pub until: Option<Year>,
    pub years: Option<u16>,
    pub dry_run: bool,
    pub rebuild: bool,
}
fn target(s: &Simulation, run: &Run) -> SimResult<Year> {
    match (run.until, run.years) {
        (Some(_), Some(_)) | (_, Some(0)) => {
            Err(Invalid("choose --until or a positive --years".into()))
        }
        (Some(y), _) => Ok(y),
        (_, Some(n)) => match s.current {
            Some(y) => y.advance(n),
            None => s.settings.start_year.advance(n - 1),
        },
        _ => s
            .settings
            .end_year
            .ok_or_else(|| Invalid("set end_year or specify --until or --years".into())),
    }
}
/// Persist one invocation as an atomic unit. A dry run takes no lock and writes nothing.
pub fn simulate(root: &Path, run: Run) -> SimResult<Report> {
    let dir = root.join(".zoned/simulation");
    let _lock = if run.dry_run {
        None
    } else {
        fs::create_dir_all(&dir)?;
        let lock = File::options()
            .append(true)
            .create(true)
            .open(dir.join("writer.lock"))?;
        lock.try_lock()
            .map_err(|e| Invalid(format!("cannot lock simulation writer · {e}")))?;
        Some(lock)
    };
    let config = parse(&fs::read_to_string(root.join("Zoned.toml"))?)?;
    let events = load_schedule(root, &config)?;
    let input = digest(&config.0);
    let path = dir.join("manifest.json");
    let (mut sim, mut meta, prefix) = if path.try_exists()? && !run.rebuild {
        let archive = Archive::open(root)?;
        let m = &archive.meta;
        let settings = config
            .0
            .simulation
            .ok_or_else(|| Failure::Drift("missing simulation".into()))?;
        if m.input != input
            || m.seed != settings.seed.unwrap_or(config.0.city.seed)
            || m.start != settings.start_year
            || settings.end_year.is_some_and(|y| y < m.current)
        {
            return Err(Failure::Drift("genesis, seed or clock".into()));
        }
        let city = archive.state_at(m.current)?;
        if fingerprint(m.current, &city) != m.fingerprint {
            return Err(Failure::Corrupt("current fingerprint differs".into()));
        }
        let mut sim = Simulation::initialize(archive.genesis, settings, events)?;
        sim.attach_population(config.0.population)?;
        sim.resume(city, m.current, archive.log)?;
        let prefix = archive.prefixes[m.sequence].clone();
        (sim, archive.meta, prefix)
    } else {
        let sim = Simulation::new(config, events)?;
        let genesis = put(&dir, "genesis", &sim.genesis, run.dry_run)?;
        let meta = Manifest {
            schema: SCHEMA,
            algorithm: ALGORITHM,
            city: sim.city.city.id.clone(),
            start: sim.settings.start_year,
            current: sim.settings.start_year,
            tick: sim.settings.tick,
            seed: sim.seed,
            interval: sim.settings.snapshot_interval,
            input,
            genesis: genesis.clone(),
            sequence: 0,
            events: vec![],
            snapshots: vec![],
            fingerprint: String::new(),
        };
        (sim, meta, genesis)
    };
    let end = target(&sim, &run)?;
    let mut prefix = prefix;
    let mut seq = meta.sequence;
    let report = sim.advance_with(end, |year, city, records| {
        for e in &records[seq..] {
            prefix = digest(&(&prefix, e))
        }
        seq = records.len();
        let cp = Checkpoint {
            schema: SCHEMA,
            year,
            genesis: meta.genesis.clone(),
            prefix: prefix.clone(),
            sequence: seq,
            city,
            fingerprint: fingerprint(year, city),
        };
        let hash = put(&dir, "snapshot", &cp, run.dry_run)?;
        meta.snapshots.push(Object { year, hash });
        Ok(())
    })?;
    if run.dry_run || report.years_advanced == 0 {
        return Ok(report);
    }
    for batch in sim.log[meta.sequence..].chunk_by(|a, b| a.year == b.year) {
        let hash = put(&dir, "events", &batch, false)?;
        meta.events.push(Object {
            year: batch[0].year,
            hash,
        });
    }
    meta.current = end;
    meta.sequence = sim.log.len();
    meta.interval = sim.settings.snapshot_interval;
    meta.fingerprint = report.fingerprint.clone();
    sync(&dir)?;
    let envelope = Envelope {
        checksum: digest(&meta),
        manifest: meta,
    };
    atomic(&dir, &path, json(&envelope).as_bytes())?;
    sync(&dir)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    // Exercise compatibility checks separately from byte corruption. Rewrite references
    // and checksums as a different producer of the same container could have done.
    #[test]
    fn incompatible_versions_and_fingerprints() {
        let root = std::env::temp_dir().join(format!("zoned-schema-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let input = include_str!("../../../../examples/minimal/Zoned.toml").to_owned()
            + "\n[simulation]\nstart_year=1900\nend_year=1900\nevent_files=['journal.toml']\n";
        fs::write(root.join("Zoned.toml"), input).unwrap();
        fs::write(
            root.join("journal.toml"),
            "[[events]]\nid='found'\nyear=1900\naction={type='milestone',title='Founded'}",
        )
        .unwrap();
        let report = simulate(&root, Run::default()).unwrap();
        let dir = root.join(".zoned/simulation");
        let path = dir.join("manifest.json");
        let original = fs::read(&path).unwrap();
        let load = || {
            serde_json::from_slice::<Envelope>(&original)
                .unwrap()
                .manifest
        };
        let overwrite = |m: Manifest| {
            fs::write(
                &path,
                json(&Envelope {
                    checksum: digest(&m),
                    manifest: m,
                }),
            )
            .unwrap()
        };
        let mut m = load();
        m.schema += 1;
        overwrite(m);
        assert!(Archive::open(&root).is_err());
        let mut m = load();
        m.fingerprint = "incorrect".into();
        overwrite(m);
        assert!(Archive::open(&root).unwrap().verify().is_err());
        let mut m = load();
        let mut cp: Checkpoint<City> = read(&dir, "snapshot", &m.snapshots[0].hash).unwrap();
        cp.schema += 1;
        cp.city.city.name = "Wrong city".into();
        cp.fingerprint = fingerprint(cp.year, &cp.city);
        m.snapshots[0].hash = put(&dir, "snapshot", &cp, false).unwrap();
        overwrite(m);
        let h = Archive::open(&root).unwrap();
        assert_eq!(
            fingerprint(h.current(), &h.state_at(h.current()).unwrap()),
            report.fingerprint
        );
        let mut m = load();
        let mut events: Vec<Applied> = read(&dir, "events", &m.events[0].hash).unwrap();
        events[0].schema += 1;
        m.events[0].hash = put(&dir, "events", &events, false).unwrap();
        overwrite(m);
        assert!(Archive::open(&root).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
