//! Life v1. Annual decisions produce resolved, replayable sparse updates.
use crate::{
    network::Node,
    simulation::{Settings, Use, Year},
    *,
};
use Error::Invalid;
use std::collections::BTreeSet;
mod allocation;
pub mod commerce;
mod query;
mod report;
pub use query::*;
mod tick;
pub(crate) use report::verify_state;
pub use report::*;
pub(crate) use tick::advance;
pub const MODEL: u16 = 1;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    pub commerce: Option<commerce::Spec>,
    pub reference_year: Year,
    pub seed: Option<u64>,
    #[serde(default)]
    pub initial_residents: u32,
    #[serde(default)]
    pub assumptions: Assumptions,
    #[serde(default)]
    pub homes: BTreeMap<Id, Housing>,
    #[serde(default)]
    pub jobs: BTreeMap<Id, Jobs>,
    #[serde(default)]
    pub people: Vec<Person>,
    #[serde(default)]
    pub cohorts: BTreeMap<String, u32>,
    #[serde(default)]
    pub orders: Vec<Order>,
    #[serde(default)]
    pub policies: Vec<Limit>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Assumptions {
    pub size_weights: Vec<u16>,
    pub age_weights: [u16; 3],
    pub given: Vec<String>,
    pub family: Vec<String>,
    pub participation: u16,
    pub retirement: u16,
    pub birth: u16,
    pub death: u16,
    pub senior_death: u16,
    pub immigration: u16,
    pub emigration: u16,
    pub walking_minutes: u16,
    pub strict: u16,
    pub default_home: Housing,
}
impl Default for Assumptions {
    fn default() -> Self {
        let names = |pool: &str| pool.split_whitespace().map(str::to_owned).collect();
        Self {
            size_weights: vec![3, 4, 2, 1],
            age_weights: [2, 7, 1],
            given: names("Jo Kit Sky Lee Bea Mo Nell Sid Finn Ida Rue Tam Ash Jan Hollis Dana"),
            family: names(
                "Brook Vale Reed Moss Stone Hill Ford North Dale Crane Field Bell Park Frost Lane Pike",
            ),
            participation: 850,
            retirement: 65,
            birth: 0,
            death: 0,
            senior_death: 0,
            immigration: 0,
            emigration: 0,
            walking_minutes: 15,
            strict: 100,
            default_home: Housing {
                units: 1,
                capacity: 5,
            },
        }
    }
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Housing {
    pub units: u16,
    pub capacity: u16,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Jobs {
    pub positions: u16,
    #[serde(default)]
    pub annual_cents: u32,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    pub id: Id,
    pub name: String,
    pub born: Year,
    pub arrived: Year,
    pub household: Id,
    pub died: Option<Year>,
    pub departed: Option<Year>,
    #[serde(default)]
    pub preferences: Preferences,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    pub year: Year,
    pub citizen: Id,
    pub join: Option<Id>,
    pub home: Option<Id>,
    pub workplace: Option<Id>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub minutes: u16,
    pub strict: bool,
    pub participates: bool,
    pub income_weight: u16,
    pub stability_seconds: u16,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            minutes: 30,
            strict: false,
            participates: true,
            income_weight: 1,
            stability_seconds: 180,
        }
    }
}

impl Spec {
    /// Validate against all known creations, including long-closed providers.
    pub(crate) fn check_targets<'a>(
        &self,
        entities: impl Iterator<Item = (&'a Id, &'a Entity)>,
    ) -> Result<()> {
        let mut homes: BTreeSet<_> = self.homes.keys().collect();
        let mut jobs: BTreeSet<_> = self.jobs.keys().collect();
        for (id, entity) in entities {
            match entity {
                Entity::Building { .. } => {
                    homes.remove(id);
                }
                Entity::Business(_) => {
                    jobs.remove(id);
                }
                _ => (),
            }
        }
        if let Some(id) = homes.first().or_else(|| jobs.first()) {
            return Err(Invalid(format!(
                "unknown population capacity target or wrong kind {id}"
            )));
        }
        Ok(())
    }
    /// Claim authored IDs before construction, even when people arrive later.
    pub(crate) fn reserved(&self) -> impl Iterator<Item = &Id> {
        self.people
            .iter()
            .map(|p| &p.id)
            .chain(self.policies.iter().map(|p| &p.id))
            .chain(
                self.people
                    .iter()
                    .map(|p| &p.household)
                    .chain(self.orders.iter().filter_map(|o| o.join.as_ref()))
                    .collect::<BTreeSet<_>>(),
            )
    }
    pub(crate) fn validate(&mut self, sim: Option<&Settings>) -> Result<()> {
        let a = &self.assumptions;
        let in_range = |y: Year| {
            y >= self.reference_year
                && sim.map_or(y == self.reference_year, |s| {
                    s.end_year.is_none_or(|e| y <= e)
                })
        };
        if !in_range(self.reference_year)
            || sim.is_some_and(|s| s.start_year > self.reference_year)
            || a.size_weights.is_empty()
            || a.size_weights.len() > 64
            || a.size_weights.iter().all(|v| *v == 0)
            || a.age_weights == [0; 3]
            || a.given.is_empty()
            || a.family.is_empty()
            || a.given
                .iter()
                .chain(&a.family)
                .any(|s| !config::printable(s))
            || [
                a.participation,
                a.birth,
                a.death,
                a.senior_death,
                a.immigration,
                a.emigration,
                a.strict,
            ]
            .iter()
            .any(|v| *v > 1000)
            || !(19..=100).contains(&a.retirement)
            || a.walking_minutes == 0
            || self.initial_residents > 100000
            || self
                .homes
                .values()
                .chain([&a.default_home])
                .any(|h| h.capacity == 0 || h.units > 1000)
        {
            return Err(Invalid(
                "invalid population year, distribution, capacity, size or per-thousand rate".into(),
            ));
        }
        for (y, n) in &self.cohorts {
            if !y
                .parse::<Year>()
                .is_ok_and(|v| in_range(v) && v.to_string() == *y && v > self.reference_year)
                || *n > 100000
            {
                return Err(Invalid(format!("invalid immigration cohort {y}")));
            }
        }
        self.people.sort_by_key(|p| p.id.clone());
        self.orders.sort_by_key(|o| (o.year, o.citizen.clone()));
        self.policies.sort_by_key(|p| p.id.clone());
        let mut ids = BTreeSet::new();
        for p in &self.people {
            if !ids.insert(&p.id)
                || !config::valid(&p.id)
                || !config::valid(&p.household)
                || !config::printable(&p.name)
                || p.born > p.arrived
                || !in_range(p.arrived)
                || p.died.is_some() && p.departed.is_some()
                || p.died
                    .or(p.departed)
                    .is_some_and(|y| y <= p.arrived || !in_range(y))
                || p.preferences.minutes == 0
                || p.preferences.income_weight > 10
            {
                return Err(Invalid(format!("invalid or duplicate biography {}", p.id)));
            }
        }
        let mut keys = BTreeSet::new();
        for o in &self.orders {
            if !keys.insert((o.year, &o.citizen))
                || !ids.contains(&o.citizen)
                || !in_range(o.year)
                || o.join.as_ref().is_some_and(|h| !config::valid(h))
                || o.join.is_none() && o.home.is_none() && o.workplace.is_none()
            {
                return Err(Invalid(format!(
                    "invalid population order for {}",
                    o.citizen
                )));
            }
        }
        for h in self
            .people
            .iter()
            .map(|p| &p.household)
            .chain(self.orders.iter().filter_map(|o| o.join.as_ref()))
        {
            if ids.contains(h) {
                return Err(Invalid(format!("household {h} conflicts with citizen")));
            }
        }
        for p in &self.policies {
            if !config::valid(&p.id)
                || !ids.insert(&p.id)
                || p.threshold > 10000
                    && !matches!(p.kind, Metric::Unhoused | Metric::UnaffordableHouseholds)
                || p.kind == Metric::UnaffordableHouseholds && self.commerce.is_none()
            {
                return Err(Invalid(format!("invalid population policy {}", p.id)));
            }
        }
        Ok(())
    }
}
/// Domain-separated, platform independent draw. Lengths are encoded by JSON.
pub fn draw(seed: u64, city: &Id, id: &Id, year: Year, key: &str) -> u64 {
    let bytes = serde_json::to_vec(&(MODEL, seed, city, id, year, key)).expect("primitive tuple");
    u64::from_le_bytes(
        blake3::hash(&bytes).as_bytes()[..8]
            .try_into()
            .expect("eight bytes"),
    )
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Resident,
    Former,
    Deceased,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Labor {
    Outside,
    Seeking,
    Employed,
    Retired,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Default)]
pub struct Screening {
    pub full: u32,
    pub disconnected: u32,
    pub over_limit: u32,
    pub eligible: u32,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Default)]
pub struct Choice {
    pub screened: Screening,
    pub destination: Option<Id>,
    pub seconds: Option<i64>,
    pub since: Option<Year>,
    pub score: Option<i64>,
    pub reason: String,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Citizen {
    pub name: String,
    pub born: Year,
    pub arrived: Year,
    pub ended: Option<Year>,
    pub source: String,
    pub status: Status,
    pub household: Option<Id>,
    pub preferences: Preferences,
    pub labor: Labor,
    pub job: Choice,
    pub coffee: Choice,
}
impl Citizen {
    pub fn age(&self, y: Year) -> u16 {
        self.ended
            .filter(|_| self.status == Status::Deceased)
            .unwrap_or(y)
            .min(y)
            .number()
            .saturating_sub(self.born.number())
    }
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unit {
    pub building: Id,
    pub slot: u16,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Household {
    pub formed: Year,
    pub dissolved: Option<Year>,
    pub members: BTreeSet<Id>,
    pub supported: bool,
    pub home: Option<Unit>,
    pub since: Option<Year>,
    pub housing_reason: String,
    pub grocery: Choice,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Default)]
pub struct Flow {
    pub opening: u32,
    pub initial: u32,
    pub births: u32,
    pub immigration: u32,
    pub deaths: u32,
    pub emigration: u32,
    pub formed: u32,
    pub dissolved: u32,
    pub displaced: u32,
    pub relocated: u32,
    pub jobs_lost: u32,
    pub grocery_lost: u32,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Frame {
    pub model: u16,
    pub retirement: u16,
    pub year: Year,
    pub seed: u64,
    pub walking_minutes: u16,
    pub flow: Flow,
    pub housing: BTreeMap<Id, Housing>,
    pub jobs: BTreeMap<Id, Jobs>,
    pub policies: Vec<Limit>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct State {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commerce: Option<commerce::Accounts>,
    pub frame: Frame,
    pub citizens: BTreeMap<Id, Citizen>,
    pub households: BTreeMap<Id, Household>,
}
/// Each annual log entry holds only changed rows, including terminal rows.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Delta {
    pub updates: State,
    pub events: Vec<Event>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Event {
    pub id: Id,
    pub year: Year,
    pub subject: Id,
    pub kind: String,
    pub before: Option<Id>,
    pub after: Option<Id>,
    pub cause: Vec<Id>,
    pub reason: String,
}
impl Delta {
    pub fn apply(&self, c: &mut City) -> Result<()> {
        let u = &self.updates;
        if u.frame.model != MODEL
            || c.population
                .as_ref()
                .is_some_and(|s| s.frame.year.number() + 1 != u.frame.year.number())
        {
            return Err(Invalid(
                "incompatible Life version or duplicate year. Rebuild history".into(),
            ));
        }
        let previous = c.population.as_ref();
        let opening = previous.map_or(0, |s| s.residents().count());
        if opening != u.frame.flow.opening as usize {
            return Err(Invalid(format!(
                "{} opening population differs from previous census",
                u.frame.year
            )));
        }
        let mut ids = BTreeSet::new();
        for event in &self.events {
            if event.year != u.frame.year || !ids.insert(&event.id) {
                return Err(Invalid(format!("invalid Life event {}", event.id)));
            }
        }
        for (id, x) in &u.citizens {
            if let Some(before) = previous.and_then(|s| s.citizens.get(id)) {
                if before.status != Status::Resident
                    || before.born != x.born
                    || before.arrived != x.arrived
                    || (before.job.destination == x.job.destination
                        && before.job.since != x.job.since)
                    || (before.job.destination != x.job.destination
                        && x.job.destination.is_some()
                        && x.job.since != Some(u.frame.year))
                {
                    return Err(Invalid(format!(
                        "{} inconsistent lifecycle for {id}",
                        u.frame.year
                    )));
                }
            } else if x.arrived != u.frame.year || x.status != Status::Resident {
                return Err(Invalid(format!(
                    "{} invalid arrival for {id}",
                    u.frame.year
                )));
            }
        }
        for (id, h) in &u.households {
            if let Some(before) = previous.and_then(|s| s.households.get(id)) {
                if before.dissolved.is_some()
                    || before.formed != h.formed
                    || (before.home == h.home && before.since != h.since)
                    || (before.home != h.home && h.home.is_some() && h.since != Some(u.frame.year))
                {
                    return Err(Invalid(format!(
                        "{} inconsistent household for {id}",
                        u.frame.year
                    )));
                }
            } else if h.formed != u.frame.year {
                return Err(Invalid(format!(
                    "{} invalid household formation for {id}",
                    u.frame.year
                )));
            }
        }
        if let Some(p) = &mut c.population {
            match (&mut p.commerce, &u.commerce) {
                (Some(a), Some(delta)) => a.merge(delta)?,
                (None, None) => (),
                _ => return Err(Invalid("Commerce changed during replay".into())),
            }
            p.frame = u.frame.clone();
            p.citizens.extend(u.citizens.clone());
            p.households.extend(u.households.clone())
        } else {
            if let Some(a) = &u.commerce {
                a.check_initial()?;
            }
            c.population = Some(u.clone())
        }
        Ok(())
    }
}
