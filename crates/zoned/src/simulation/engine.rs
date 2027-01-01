use super::*;

/// A clock before its first tick has no committed year.
pub struct Simulation {
    pub(super) population: Option<population::Spec>,
    pub(super) genesis: City,
    pub(super) city: City,
    pub(super) settings: Settings,
    pub(super) seed: u64,
    pub(super) current: Option<Year>,
    pub(super) log: Vec<Applied>,
    schedule: Vec<Scheduled>,
    used: BTreeSet<Id>,
    reserved: BTreeSet<Id>,
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub start: Year,
    pub previous: Option<Year>,
    pub end: Year,
    pub years_advanced: u16,
    pub events_applied: usize,
    pub categories: BTreeMap<String, usize>,
    pub created: usize,
    pub modified: usize,
    pub removed: usize,
    pub snapshots: Vec<Year>,
    /// Blocking or warning findings on years where state changed.
    pub findings: BTreeMap<Year, Vec<Id>>,
    pub policies: Vec<policy::Report>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub census: Option<population::Stats>,
    pub fingerprint: String,
}
pub fn fingerprint(year: Year, city: &City) -> String {
    digest(&(SCHEMA, year, city))
}
fn known(c: &City) -> BTreeSet<Id> {
    c.entities
        .keys()
        .cloned()
        .chain(c.policies.iter().map(|p| p.id.clone()))
        .chain([c.city.id.clone()])
        .collect()
}
pub(super) fn refresh(c: &mut City) -> SimResult<()> {
    generation::validate_footprints(&c.entities)?;
    let mut streets = 0;
    let mut blocks = 0;
    for e in c.entities.values() {
        match e {
            Entity::Street(_) => streets += 1,
            Entity::Block { .. } => blocks += 1,
            Entity::Business(b) if !matches!(c.entities.get(&b.street),Some(Entity::Street(s)) if s.kind!=Kind::Railway&&network::on(s,b.at)) =>
            {
                return Err(Invalid(format!(
                    "{} depends on {}. Relocate or close it first",
                    b.id, b.street
                )));
            }
            _ => (),
        }
    }
    if streets > 1024 || blocks > 4096 {
        return Err(Invalid("exceeded 1024 streets or 4096 blocks".into()));
    }
    c.edges = network::construct(&c.entities)?;
    Ok(())
}
pub(super) fn forward(c: &mut City, records: &[Applied]) -> SimResult<()> {
    for e in records {
        e.apply(c)?
    }
    if !records.is_empty() {
        refresh(c)?
    }
    Ok(())
}
pub(super) fn from_genesis(genesis: &City, log: &[Applied], year: Year) -> SimResult<City> {
    let mut city = genesis.clone();
    forward(&mut city, &log[..log.partition_point(|e| e.year <= year)])?;
    Ok(city)
}
impl Simulation {
    /// Compile the starting definition once. Events can come from files or a caller.
    pub fn new(config: Config, events: Vec<Scheduled>) -> SimResult<Self> {
        let settings = config
            .0
            .simulation
            .clone()
            .ok_or_else(|| Invalid("add [simulation] with start_year to Zoned.toml".into()))?;
        let spec = config.0.population.clone();
        let genesis = compile(config)?;
        let mut sim = Self::initialize(genesis, settings, events)?;
        sim.attach_population(spec)?;
        Ok(sim)
    }
    pub fn initialize(
        genesis: City,
        settings: Settings,
        mut events: Vec<Scheduled>,
    ) -> SimResult<Self> {
        order(&settings, &mut events)?;
        let seed = settings.seed.unwrap_or(genesis.city.seed);
        let used = known(&genesis);
        Ok(Self {
            population: None,
            city: genesis.clone(),
            genesis,
            seed,
            settings,
            schedule: events,
            current: None,
            used,
            reserved: BTreeSet::new(),
            log: vec![],
        })
    }
    pub(super) fn attach_population(
        &mut self,
        population: Option<population::Spec>,
    ) -> SimResult<()> {
        if let Some(spec) = &population {
            if let Some(terms) = &spec.commerce {
                let mut known: BTreeSet<_> = self
                    .genesis
                    .entities
                    .iter()
                    .filter_map(|(id, e)| match e {
                        Entity::Business(b) if b.services.iter().any(|s| s.0 == "grocery") => {
                            Some(id)
                        }
                        _ => None,
                    })
                    .collect();
                let mut active = known.clone();
                let mut required = BTreeSet::new();
                let mut year = spec.reference_year;
                for entry in &self.schedule {
                    if entry.event.year > year {
                        required.extend(active.iter().copied());
                        year = entry.event.year;
                    }
                    match &entry.event.action {
                        Action::Open { id, services, .. }
                            if services.iter().any(|s| s.0 == "grocery") =>
                        {
                            known.insert(id);
                            active.insert(id);
                        }
                        Action::Close { business } => {
                            active.remove(business);
                        }
                        _ => (),
                    }
                }
                required.extend(active);
                terms.check_targets(&known, &required)?;
            }
            self.reserved = spec.reserved().cloned().collect();
        }
        self.population = population;
        Ok(())
    }
    pub fn current(&self) -> Option<Year> {
        self.current
    }
    pub fn city(&self) -> &City {
        &self.city
    }
    pub fn timeline(&self) -> &[Applied] {
        &self.log
    }
    pub fn state_at(&self, y: Year) -> SimResult<City> {
        if y < self.settings.start_year || self.current.is_none_or(|end| y > end) {
            return Err(Invalid(format!("{y} outside committed history")));
        }
        from_genesis(&self.genesis, &self.log, y)
    }
    pub fn history(&self, id: &Id) -> impl Iterator<Item = &Applied> {
        self.log.iter().filter(move |e| e.affected.contains(id))
    }
    pub(super) fn resume(&mut self, city: City, current: Year, log: Vec<Applied>) -> SimResult<()> {
        let prefix = &self.schedule[..self.schedule.partition_point(|s| s.event.year <= current)];
        let authored = log.iter().filter(|e| e.population.is_none());
        if prefix.len() != authored.clone().count() {
            return Err(Failure::Drift(format!("event count through {current}")));
        }
        for (s, e) in prefix.iter().zip(authored) {
            if digest(s) != e.definition {
                return Err(Failure::Drift(format!("event {} in {}", e.id, e.year)));
            }
            self.used.extend(e.changes.keys().cloned());
        }
        self.log = log;
        self.current = Some(current);
        self.city = city;
        Ok(())
    }
    pub fn advance_one_year(&mut self) -> SimResult<Report> {
        let y = match self.current {
            Some(y) => y.advance(1)?,
            None => self.settings.start_year,
        };
        self.advance_to(y)
    }
    pub fn advance_to(&mut self, target: Year) -> SimResult<Report> {
        self.advance_with(target, |_, _, _| Ok(()))
    }
    pub(super) fn advance_with(
        &mut self,
        target: Year,
        mut checkpoint: impl FnMut(Year, &City, &[Applied]) -> SimResult<()>,
    ) -> SimResult<Report> {
        self.settings.check(target)?;
        if self.current.is_some_and(|y| target < y) {
            return Err(Invalid(
                "cannot advance backward. Use inspect --year or replay --verify".into(),
            ));
        }
        let previous = self.current;
        let first = self.log.len();
        let mut snapshots = vec![];
        let mut findings = BTreeMap::new();
        while self.current != Some(target) {
            let year = match self.current {
                Some(y) => y.advance(1)?,
                None => self.settings.start_year,
            };
            let start = self.log.len();
            let batch = &self.schedule[self.schedule.partition_point(|s| s.event.year < year)..];
            let count = batch.partition_point(|s| s.event.year == year);
            let spec = self
                .population
                .as_ref()
                .filter(|s| s.reference_year <= year);
            if count > 0 || spec.is_some() {
                // Stage just the live city, never the accumulated log. Commit only after all events succeed.
                let mut next = self.city.clone();
                let mut records = Vec::with_capacity(count);
                let mut created = BTreeSet::new();
                let mut dirty = false;
                for s in &batch[..count] {
                    let record = transition::resolve(
                        &next,
                        s,
                        (start + records.len() + 1) as u64,
                        self.seed,
                        &self.used,
                    )
                    .map_err(|e| s.error(e))?;
                    for (id, ch) in &record.changes {
                        if ch.creates()
                            && (self.reserved.contains(id) || !created.insert(id.clone()))
                        {
                            return Err(s.error(format!("duplicate or retired entity {id}")));
                        }
                    }
                    record.apply(&mut next).map_err(|e| s.error(e))?;
                    match &s.event.action {
                        Action::StreetRemove { .. }
                        | Action::StreetEdit { .. }
                        | Action::StreetAdd { .. }
                        | Action::Establish { .. } => {
                            // Reject intermediate overlaps and dangling entrances immediately.
                            refresh(&mut next).map_err(|e| s.error(e))?;
                            dirty = false;
                        }
                        Action::Construct { .. }
                        | Action::Demolish { .. }
                        | Action::Open { .. }
                        | Action::Close { .. }
                        | Action::Relocate { .. } => dirty = true,
                        _ => (),
                    }
                    records.push(record);
                }
                if dirty {
                    refresh(&mut next).map_err(|e| batch[count - 1].error(e))?;
                }
                if let Some(spec) = spec {
                    if self.settings.end_year == Some(year) {
                        let additions = self
                            .log
                            .iter()
                            .chain(&records)
                            .flat_map(|r| &r.changes)
                            .filter_map(|(id, op)| match op {
                                Change::Create { entity } => Some((id, entity)),
                                _ => None,
                            });
                        spec.check_targets(self.genesis.entities.iter().chain(additions))?;
                    }
                    let delta = population::advance(&next, spec, year, &records)?;
                    delta.apply(&mut next)?;
                    records.push(Applied {
                        schema: SCHEMA,
                        sequence: (start + records.len() + 1) as u64,
                        year,
                        priority: i32::MAX,
                        id: Id(format!("~life:{year}")),
                        source: "life-v1".into(),
                        kind: "population.year".into(),
                        description: None,
                        summary: format!("{} life events", delta.events.len()),
                        definition: digest(&(population::MODEL, spec, year)),
                        affected: delta.events.iter().map(|e| e.subject.clone()).collect(),
                        changes: BTreeMap::new(),
                        population: Some(Box::new(delta)),
                    });
                }
                let mut failed: Vec<_> = policy::evaluate(&next)
                    .into_iter()
                    .filter(|r| r.status != policy::Status::Pass)
                    .map(|r| r.policy.id)
                    .collect();
                if let Some(p) = &next.population {
                    failed.extend(
                        p.stats()
                            .findings
                            .into_iter()
                            .filter(|f| f.status == "fail")
                            .map(|f| f.policy.id),
                    );
                }
                if !failed.is_empty() {
                    findings.insert(year, failed);
                }
                self.city = next;
                self.used.extend(created);
                self.log.extend(records);
            }
            self.current = Some(year);
            if (year.0 - self.settings.start_year.0).is_multiple_of(self.settings.snapshot_interval)
            {
                checkpoint(year, &self.city, &self.log)?;
                snapshots.push(year);
            }
        }
        let added = &self.log[first..];
        let mut categories = BTreeMap::new();
        let (mut created, mut modified, mut removed) = (0, 0, 0);
        for e in added {
            *categories.entry(e.kind.clone()).or_default() += 1;
            for ch in e.changes.values() {
                if ch.creates() {
                    created += 1
                } else if ch.removes() {
                    removed += 1
                } else {
                    modified += 1
                }
            }
        }
        Ok(Report {
            start: self.settings.start_year,
            previous,
            end: target,
            years_advanced: target.0 - previous.map_or(self.settings.start_year.0 - 1, |y| y.0),
            events_applied: added.len(),
            categories,
            created,
            modified,
            removed,
            snapshots,
            findings,
            policies: policy::evaluate(&self.city),
            census: self.city.population.as_ref().map(population::State::stats),
            fingerprint: fingerprint(target, &self.city),
        })
    }
}
