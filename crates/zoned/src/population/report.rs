use super::*;
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Unhoused,
    UnaffordableHouseholds,
    Unemployment,
    GroceryCoverage,
    Vacancy,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Limit {
    pub id: Id,
    pub kind: Metric,
    pub threshold: u32,
    #[serde(default)]
    pub severity: Severity,
}
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Finding {
    pub policy: Limit,
    pub applicable: u32,
    pub actual: Option<u32>,
    pub status: String,
    pub blocks: bool,
    pub affected: Vec<Id>,
}
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Stats {
    pub year: Year,
    pub flow: Flow,
    pub population_change: i64,
    pub net_migration: i64,
    pub residents: u32,
    pub historical: u32,
    pub ages: BTreeMap<u16, u32>,
    pub median_age: Option<u16>,
    pub households: u32,
    pub sizes: BTreeMap<u32, u32>,
    pub mean_size_hundredths: Option<u32>,
    pub supported: u32,
    pub buildings: u32,
    pub units: u32,
    pub capacity: u64,
    pub occupied: u32,
    pub vacant: u32,
    pub vacancy_bp: Option<u32>,
    pub unhoused: u32,
    pub no_origin: u32,
    pub positions: u32,
    pub employed: u32,
    pub openings: u32,
    pub seeking: u32,
    pub outside: u32,
    pub retired: u32,
    pub participation_bp: Option<u32>,
    pub unemployment_bp: Option<u32>,
    pub grocery_households: u32,
    pub reachable: u32,
    pub within_target: u32,
    pub coverage_bp: Option<u32>,
    pub unreachable: u32,
    pub unmet: u32,
    pub median_seconds: Option<i64>,
    pub p95_seconds: Option<i64>,
    pub findings: Vec<Finding>,
}
fn ratio(n: u32, d: u32) -> Option<u32> {
    (d > 0).then(|| (10000 * u64::from(n) / u64::from(d)) as u32)
}
fn percentile<T: Copy>(sorted: &[T], pc: usize) -> Option<T> {
    sorted
        .get((sorted.len() * pc).div_ceil(100).checked_sub(1)?)
        .copied()
}
impl State {
    pub fn residents(&self) -> impl Iterator<Item = (&Id, &Citizen)> {
        self.citizens
            .iter()
            .filter(|(_, x)| x.status == Status::Resident)
    }
    pub fn active(&self) -> impl Iterator<Item = (&Id, &Household)> {
        self.households
            .iter()
            .filter(|(_, h)| h.dissolved.is_none())
    }
    pub fn stats(&self) -> Stats {
        let year = self.frame.year;
        let flow = self.frame.flow.clone();
        let (mut employed, mut seeking, mut outside, mut retired) = (0, 0, 0, 0);
        let mut ages = BTreeMap::new();
        let mut years = vec![];
        for (_, x) in self.residents() {
            match x.labor {
                Labor::Employed => employed += 1,
                Labor::Seeking => seeking += 1,
                Labor::Retired => retired += 1,
                Labor::Outside => outside += 1,
            }
            years.push(x.age(year));
            *ages.entry(x.age(year)).or_default() += 1;
        }
        years.sort_unstable();
        let residents = years.len() as u32;
        let mut sizes = BTreeMap::new();
        let mut times = vec![];
        let (mut households, mut occupied, mut no_origin, mut grocery_households, mut supported) =
            (0, 0, 0, 0, 0);
        for (_, h) in self.active() {
            households += 1;
            supported += u32::from(h.supported);
            *sizes.entry(h.members.len() as u32).or_default() += 1;
            if h.home.is_some() {
                occupied += 1
            } else {
                no_origin += h.members.len() as u32
            }
            if let Some(t) = h.grocery.seconds {
                times.extend(std::iter::repeat_n(t, h.members.len()));
                grocery_households += 1
            }
        }
        times.sort_unstable();
        let reachable = times.len() as u32;
        let target = i64::from(self.frame.walking_minutes) * 60;
        let within_target = times.partition_point(|t| *t <= target) as u32;
        let units = self
            .frame
            .housing
            .values()
            .map(|h| u32::from(h.units))
            .sum::<u32>();
        let capacity = self
            .frame
            .housing
            .values()
            .map(|h| u64::from(h.units) * u64::from(h.capacity))
            .sum();
        let positions = self
            .frame
            .jobs
            .values()
            .map(|j| u32::from(j.positions))
            .sum::<u32>();
        let unhoused = households - occupied;
        let vacant = units - occupied;
        let unemployment_bp = ratio(seeking, employed + seeking);
        let vacancy_bp = ratio(vacant, units);
        let coverage_bp = ratio(within_target, residents);
        let mut findings = vec![];
        for policy in &self.frame.policies {
            let (actual, applicable, minimum, affected) = match policy.kind {
                Metric::UnaffordableHouseholds => {
                    let ids: Vec<_> = self
                        .commerce
                        .iter()
                        .flat_map(|a| &a.households)
                        .filter(|(_, b)| b.reason == "unaffordable")
                        .map(|(id, _)| id.clone())
                        .collect();
                    (
                        (households > 0).then_some(ids.len() as u32),
                        households,
                        false,
                        ids,
                    )
                }
                Metric::Unhoused => (
                    (households > 0).then_some(unhoused),
                    households,
                    false,
                    self.active()
                        .filter(|(_, h)| h.home.is_none())
                        .map(|(id, _)| id.clone())
                        .collect(),
                ),
                Metric::Unemployment => (
                    unemployment_bp,
                    employed + seeking,
                    false,
                    self.residents()
                        .filter(|(_, x)| x.labor == Labor::Seeking)
                        .map(|(id, _)| id.clone())
                        .collect(),
                ),
                Metric::GroceryCoverage => (
                    coverage_bp,
                    residents,
                    true,
                    self.active()
                        .filter(|(_, h)| h.grocery.seconds.is_none_or(|t| t > target))
                        .flat_map(|(_, h)| h.members.iter().cloned())
                        .collect(),
                ),
                Metric::Vacancy => (vacancy_bp, units, true, vec![]),
            };
            let fail = actual.is_some_and(|v| {
                if minimum {
                    v < policy.threshold
                } else {
                    v > policy.threshold
                }
            });
            findings.push(Finding {
                policy: policy.clone(),
                actual,
                applicable,
                affected,
                status: if fail {
                    "fail"
                } else if actual.is_none() {
                    "not_applicable"
                } else {
                    "pass"
                }
                .into(),
                blocks: fail && policy.severity == Severity::Error,
            });
        }
        Stats {
            year,
            population_change: i64::from(residents) - i64::from(flow.opening),
            net_migration: i64::from(flow.immigration) - i64::from(flow.emigration),
            flow,
            residents,
            historical: self.citizens.len() as u32,
            ages,
            median_age: percentile(&years, 50),
            households,
            sizes,
            mean_size_hundredths: (households > 0).then(|| 100 * residents / households),
            supported,
            buildings: self.frame.housing.len() as u32,
            units,
            capacity,
            occupied,
            vacant,
            vacancy_bp,
            unhoused,
            no_origin,
            positions,
            employed,
            openings: positions - employed,
            seeking,
            outside,
            retired,
            participation_bp: ratio(employed + seeking, residents),
            unemployment_bp,
            grocery_households,
            reachable,
            within_target,
            coverage_bp,
            unreachable: residents - reachable - no_origin,
            unmet: residents - reachable,
            median_seconds: percentile(&times, 50),
            p95_seconds: percentile(&times, 95),
            findings,
        }
    }
}
pub fn verify(c: &City) -> Result<()> {
    if let Some(p) = &c.population {
        verify_state(c, p, true)?
    }
    Ok(())
}
pub(crate) fn verify_state(c: &City, p: &State, deep: bool) -> Result<()> {
    let y = p.frame.year;
    if c.walking_mm_s <= 0 {
        return Err(Invalid("invalid walking speed".into()));
    }
    let fail = |id: &Id, reason: &str| Invalid(format!("Life {y} · {id} · {reason}"));
    let mut used = BTreeSet::new();
    let mut jobs = BTreeMap::new();
    let routes = deep.then(|| allocation::Routes::new(c));
    let check = |id: &Id, h: &Household, v: &Choice, service: Option<&str>| -> Result<()> {
        if let Some(dest) = &v.destination {
            if !matches!(c.entities.get(dest),Some(Entity::Business(b)) if service.is_none_or(|s|b.services.iter().any(|i|i.0==s)))
                || v.since.is_none_or(|t| t > y)
                || v.seconds.is_none()
                || h.home.is_none()
                || routes
                    .as_ref()
                    .is_some_and(|r| h.home.as_ref().and_then(|u| r.time(u, dest)) != v.seconds)
            {
                return Err(fail(id, "invalid provider or walking route"));
            }
        } else if v.since.is_some() || v.seconds.is_some() {
            return Err(fail(id, "orphaned route"));
        }
        Ok(())
    };
    if p.frame.model != MODEL
        || (p.commerce.is_none()
            && p.frame
                .policies
                .iter()
                .any(|v| v.kind == Metric::UnaffordableHouseholds))
        || p.frame.housing.len()
            != c.entities
                .values()
                .filter(|e| allocation::residential(e))
                .count()
        || p.frame
            .housing
            .keys()
            .any(|b| !c.entities.get(b).is_some_and(allocation::residential))
        || p.frame
            .jobs
            .keys()
            .any(|j| !matches!(c.entities.get(j), Some(Entity::Business(_))))
    {
        return Err(fail(&c.city.id, "incompatible version or invalid capacity"));
    }
    for (id, h) in &p.households {
        if c.entities.contains_key(id)
            || p.citizens.contains_key(id)
            || h.formed > y
            || h.dissolved.is_some_and(|t| t < h.formed || t > y)
            || h.members.is_empty() != h.dissolved.is_some()
            || h.members
                .iter()
                .any(|m| p.citizens.get(m).and_then(|x| x.household.as_ref()) != Some(id))
        {
            return Err(fail(id, "inconsistent membership"));
        }
        if let Some(u) = &h.home {
            if h.dissolved.is_some()
                || !used.insert(u)
                || h.since.is_none_or(|t| t < h.formed || t > y)
                || p.frame.housing.get(&u.building).is_none_or(|b| {
                    u.slot == 0 || u.slot > b.units || usize::from(b.capacity) < h.members.len()
                })
            {
                return Err(fail(id, "invalid dwelling or capacity"));
            }
        } else if h.since.is_some() {
            return Err(fail(id, "missing dwelling"));
        }
        check(id, h, &h.grocery, Some("grocery"))?;
    }
    for (id, x) in &p.citizens {
        if x.status == Status::Resident {
            let age = x.age(y);
            let appropriate = if age >= p.frame.retirement {
                x.labor == Labor::Retired
            } else if age < 18 || !x.preferences.participates {
                x.labor == Labor::Outside
            } else {
                matches!(x.labor, Labor::Seeking | Labor::Employed)
            };
            if !appropriate {
                return Err(fail(
                    id,
                    "employment inconsistent with age or participation",
                ));
            }
        }
        if c.entities.contains_key(id)
            || x.born > x.arrived
            || x.arrived > y
            || x.ended.is_some_and(|v| v > y || v < x.arrived)
            || (x.status == Status::Resident) != (x.household.is_some() && x.ended.is_none())
            || (x.labor == Labor::Employed) != x.job.destination.is_some()
        {
            return Err(fail(id, "inconsistent biography"));
        }
        if let Some(h) = &x.household {
            let h = p
                .households
                .get(h)
                .filter(|h| h.members.contains(id) && x.ended.is_none())
                .ok_or_else(|| fail(id, "missing household"))?;
            check(id, h, &x.job, None)?;
            check(id, h, &x.coffee, Some("coffee"))?;
            if let Some(j) = &x.job.destination {
                let n = jobs.entry(j).or_insert(0u32);
                *n += 1;
                if p.frame
                    .jobs
                    .get(j)
                    .is_none_or(|cap| *n > u32::from(cap.positions))
                {
                    return Err(fail(j, "excess employment"));
                }
            }
        } else if x.ended.is_none() || x.labor != Labor::Outside || x.coffee.destination.is_some() {
            return Err(fail(id, "inactive citizen holding resources"));
        }
    }
    if let Some(a) = &p.commerce {
        a.verify(c, p, routes.as_ref())?;
    }
    let f = &p.frame.flow;
    if u64::from(f.opening) + u64::from(f.initial) + u64::from(f.births) + u64::from(f.immigration)
        != p.residents().count() as u64 + u64::from(f.deaths) + u64::from(f.emigration)
    {
        return Err(fail(&c.city.id, "population does not balance"));
    }
    Ok(())
}
