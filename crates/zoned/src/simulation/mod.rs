//! Annual history. Authoring is separate from the resolved log and from local storage.
use crate::{
    config::{printable, valid},
    *,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path},
};

pub const SCHEMA: u32 = 1;
#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error("{0}")]
    Invalid(String),
    #[error("{file} · {year} event '{id}' ({kind}) · {reason}")]
    Event {
        file: String,
        year: Year,
        id: Id,
        kind: String,
        reason: String,
    },
    #[error("history integrity error · {0}")]
    Corrupt(String),
    #[error(
        "historical inputs changed ({0}). Review changes and use simulate --rebuild to replace history"
    )]
    Drift(String),
    #[error(transparent)]
    Config(#[from] crate::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("invalid history data · {0}")]
    Decode(#[from] serde_json::Error),
}
pub type SimResult<T> = std::result::Result<T, Failure>;
use Failure::Invalid;
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(try_from = "i32")]
pub struct Year(u16);
impl TryFrom<i32> for Year {
    type Error = Failure;
    fn try_from(n: i32) -> SimResult<Self> {
        if !(1..=9999).contains(&n) {
            return Err(Invalid(format!("year {n} outside 1..9999")));
        }
        Ok(Self(n as u16))
    }
}
impl std::str::FromStr for Year {
    type Err = Failure;
    fn from_str(s: &str) -> SimResult<Self> {
        s.parse::<i32>()
            .map_err(|_| Invalid(format!("invalid year {s}")))?
            .try_into()
    }
}
impl std::fmt::Display for Year {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl Year {
    pub fn number(self) -> u16 {
        self.0
    }
    pub fn advance(self, n: u16) -> SimResult<Self> {
        (i32::from(self.0) + i32::from(n)).try_into()
    }
}
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Tick {
    #[default]
    Year,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub start_year: Year,
    pub end_year: Option<Year>,
    #[serde(default)]
    pub tick: Tick,
    pub seed: Option<u64>,
    #[serde(default = "interval")]
    pub snapshot_interval: u16,
    #[serde(default)]
    pub event_files: Vec<String>,
}
fn interval() -> u16 {
    10
}
impl Settings {
    pub(crate) fn validate(&self) -> crate::Result<()> {
        if self.end_year.is_some_and(|y| y < self.start_year) || self.snapshot_interval == 0 {
            return Err(Error::Invalid(
                "end_year must be >= start_year and snapshot_interval positive".into(),
            ));
        }
        for f in &self.event_files {
            if f.is_empty()
                || f.contains('\\')
                || f.split('/').any(str::is_empty)
                || Path::new(f)
                    .components()
                    .any(|c| !matches!(c, Component::Normal(_)))
                || f.split('/').any(|p| p == ".")
            {
                return Err(Error::Invalid(format!(
                    "expected a project-relative event path, got {f}"
                )));
            }
        }
        Ok(())
    }
    fn check(&self, y: Year) -> SimResult<()> {
        if y < self.start_year || self.end_year.is_some_and(|end| y > end) {
            return Err(Invalid(format!("{y} outside configured simulation years")));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Use {
    Residential,
    Commercial,
    Industrial,
    Civic,
    Transportation,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Zone {
    Residential,
    Commercial,
    Industrial,
    MixedUse,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    #[serde(rename = "use")]
    pub usage: Use,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, tag = "type")]
pub enum Action {
    #[serde(rename = "milestone")]
    Milestone { title: String, entity: Option<Id> },
    #[serde(rename = "district.establish")]
    Establish {
        district: District,
        #[serde(default)]
        homes: bool,
    },
    #[serde(rename = "district.rezone")]
    Rezone { district: Id, zoning: Zone },
    #[serde(rename = "building.construct")]
    Construct {
        id: Id,
        parcel: Id,
        profile: Profile,
    },
    #[serde(rename = "building.change_use")]
    ChangeUse {
        building: Id,
        #[serde(rename = "use")]
        usage: Use,
    },
    #[serde(rename = "building.demolish")]
    Demolish { building: Id },
    #[serde(rename = "entity.rename")]
    Rename { entity: Id, name: String },
    #[serde(rename = "business.open")]
    Open {
        id: Id,
        name: String,
        building: Id,
        #[serde(default)]
        services: Vec<Id>,
        address: Option<String>,
    },
    #[serde(rename = "business.close")]
    Close { business: Id },
    #[serde(rename = "business.relocate")]
    Relocate {
        business: Id,
        building: Id,
        address: Option<String>,
    },
    #[serde(rename = "street.construct")]
    StreetAdd { street: Street },
    #[serde(rename = "street.modify")]
    StreetEdit { street: Street },
    #[serde(rename = "street.remove")]
    StreetRemove { street: Id },
    #[serde(rename = "plaza.establish")]
    PlazaAdd { plaza: Plaza },
    #[serde(rename = "plaza.remove")]
    PlazaRemove { plaza: Id },
    #[serde(rename = "policy.enact")]
    Enact { policy: Policy },
    #[serde(rename = "policy.update")]
    Update { policy: Policy },
    #[serde(rename = "policy.repeal")]
    Repeal { policy: Id },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub id: Id,
    pub year: Year,
    #[serde(default)]
    pub priority: i32,
    pub description: Option<String>,
    pub action: Action,
}
#[derive(Debug, Clone, Serialize)]
pub struct Scheduled {
    pub source: String,
    pub event: Event,
}
impl Scheduled {
    fn kind(&self) -> String {
        serde_json::to_value(&self.event.action).expect("typed action")["type"]
            .as_str()
            .expect("action tag")
            .into()
    }
    fn error(&self, reason: impl ToString) -> Failure {
        Failure::Event {
            file: self.source.clone(),
            year: self.event.year,
            id: self.event.id.clone(),
            kind: self.kind(),
            reason: reason.to_string(),
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    events: Vec<Event>,
}
pub fn parse_events(file: &str, text: &str) -> SimResult<Vec<Scheduled>> {
    let batch: Batch = toml::from_str(text).map_err(|e| Invalid(format!("{file}\n{e}")))?;
    Ok(batch
        .events
        .into_iter()
        .map(|event| Scheduled {
            event,
            source: file.into(),
        })
        .collect())
}
pub fn load_schedule(root: &Path, config: &Config) -> SimResult<Vec<Scheduled>> {
    let Some(settings) = &config.0.simulation else {
        return Ok(vec![]);
    };
    let mut files = settings.event_files.clone();
    files.sort();
    let mut events = vec![];
    for file in files {
        let text = fs::read_to_string(root.join(&file))
            .map_err(|e| Invalid(format!("event file {file} · {e}")))?;
        events.extend(parse_events(&file, &text)?);
    }
    order(settings, &mut events)?;
    Ok(events)
}
fn order(settings: &Settings, events: &mut [Scheduled]) -> SimResult<()> {
    settings.validate()?;
    events.sort_by(|a, b| {
        let (a, b) = (&a.event, &b.event);
        (a.year, a.priority, &a.id).cmp(&(b.year, b.priority, &b.id))
    });
    let mut ids = BTreeSet::new();
    for s in events {
        settings.check(s.event.year).map_err(|e| s.error(e))?;
        if !valid(&s.event.id) || !ids.insert(&s.event.id) {
            return Err(s.error("invalid or duplicate event ID"));
        }
        if let Action::Open { services, .. } = &mut s.event.action {
            services.sort();
        }
    }
    Ok(())
}
mod transition;
pub use transition::{Applied, Change};
fn digest(v: &impl Serialize) -> String {
    blake3::hash(&serde_json::to_vec(v).expect("canonical model")).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time() {
        assert!(Year::try_from(0).is_err());
        assert!(Year::try_from(9999).unwrap().advance(1).is_err());
        assert_eq!(
            Year::try_from(1900).unwrap().advance(3).unwrap().number(),
            1903
        );
    }
    #[test]
    fn strict() {
        let event = "[[events]]\nid='x'\nyear=1990\naction={type='milestone',title='Test'}";
        assert!(parse_events("a", event).is_ok());
        for text in [
            event.replace("milestone", "unknown"),
            event.replace("title=", "extra=2,title="),
            event.replace("year=", "bad=1\nyear="),
        ] {
            assert!(parse_events("a", &text).is_err())
        }
    }
}
mod engine;
pub use engine::*;
mod storage;
pub use storage::{Archive, Run, simulate};
mod query;
pub use query::{History, Stats, Status};
