use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Serialize, Deserialize, Clone, PartialOrd, Ord, PartialEq, Eq)]
pub struct Id(pub String);
impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
pub struct Point(pub i64, pub i64);
impl Point {
    fn normalize(&mut self) -> Result<()> {
        for v in [&mut self.0, &mut self.1] {
            if v.unsigned_abs() > 100_000 {
                return Err(Error::Invalid(
                    "coordinates must be within ±100000 m".into(),
                ));
            }
            *v *= 1000;
        }
        Ok(())
    }
}
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub min: Point,
    pub max: Point,
}
impl Rect {
    pub fn contains(self, Point(x, y): Point) -> bool {
        (self.min.0..=self.max.0).contains(&x) && (self.min.1..=self.max.1).contains(&y)
    }
    fn normalize(&mut self) -> Result<()> {
        self.min.normalize()?;
        self.max.normalize()?;
        if self.min.0 >= self.max.0 || self.min.1 >= self.max.1 {
            return Err(Error::Invalid(
                "rectangle min must be less than max on both axes".into(),
            ));
        }
        Ok(())
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Municipality {
    pub id: Id,
    pub name: String,
    pub seed: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Pedestrian,
    TransitBoulevard,
    Railway,
}
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Street {
    pub id: Id,
    pub name: String,
    pub from: Point,
    pub to: Point,
    #[serde(default)]
    pub kind: Kind,
    #[serde(default)]
    pub level: i16,
    #[serde(default)]
    pub generated_by: Option<Id>,
}
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Plaza {
    pub id: Id,
    pub name: String,
    pub center: Point,
    pub radius: i64,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    pub(crate) schema_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) population: Option<crate::population::Spec>,
    #[serde(skip_serializing)]
    pub(crate) commerce: Option<crate::population::commerce::Spec>,
    #[serde(skip_serializing)]
    pub(crate) simulation: Option<crate::simulation::Settings>,
    #[serde(default = "speed")]
    pub(crate) walking_mm_s: i64,
    #[serde(default)]
    pub(crate) businesses: Vec<Business>,
    #[serde(default)]
    pub(crate) policies: Vec<Policy>,
    pub(crate) city: Municipality,
    pub(crate) boundary: Rect,
    #[serde(default)]
    pub(crate) streets: Vec<Street>,
    #[serde(default)]
    pub(crate) districts: Vec<District>,
    #[serde(default)]
    pub(crate) plazas: Vec<Plaza>,
}
pub(crate) fn printable(s: &str) -> bool {
    !s.trim().is_empty()
        && !s
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
}
pub(crate) fn valid(id: &Id) -> bool {
    !id.0.is_empty()
        && id
            .0
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
/// Validated, normalized input. Construct only through parse.
#[derive(Debug, Clone)]
pub struct Config(pub(crate) Input);
pub fn parse(source: &str) -> Result<Config> {
    validate(toml::from_str(source)?)
}
pub(crate) fn validate(mut c: Input) -> Result<Config> {
    if let Some(sim) = &c.simulation {
        sim.validate()?;
    }
    if c.population.as_ref().is_some_and(|p| {
        p.policies
            .iter()
            .any(|v| v.kind == crate::population::Metric::UnaffordableHouseholds)
    }) {
        return Err(Error::Invalid(
            "put unaffordable_households under [[commerce.policies]]".into(),
        ));
    }
    if let Some(mut terms) = c.commerce.take() {
        let p = c
            .population
            .as_mut()
            .ok_or_else(|| Error::Invalid("commerce requires [population]".into()))?;
        terms.validate()?;
        p.policies.append(&mut terms.policies);
        p.commerce = Some(terms);
    }
    if let Some(p) = &mut c.population {
        p.validate(c.simulation.as_ref())?;
    }
    if c.schema_version != 1 {
        return Err(Error::Invalid("expected schema_version = 1".into()));
    }
    c.boundary.normalize()?;
    let mut ids = BTreeSet::new();
    let mut register = |id: &Id, name: &str| -> Result<()> {
        if !valid(id) || !printable(name) {
            return Err(Error::Invalid(format!(
                "invalid id or name for {id}, use [a-z0-9-]+ and printable names"
            )));
        }
        if !ids.insert(id.clone()) {
            return Err(Error::Invalid(format!("duplicate id {id}")));
        }
        Ok(())
    };
    register(&c.city.id, &c.city.name)?;
    if let Some(spec) = &c.population {
        for id in spec.reserved() {
            register(id, "population")?
        }
    }
    c.streets.sort_by_key(|s| s.id.clone());
    for s in &mut c.streets {
        register(&s.id, &s.name)?;
        if s.generated_by.is_some() {
            return Err(Error::Invalid("generated_by is reserved".into()));
        }
        s.from.normalize()?;
        s.to.normalize()?;
        if s.from == s.to {
            return Err(Error::Invalid(format!("{} has zero length", s.id)));
        }
        if !c.boundary.contains(s.from) || !c.boundary.contains(s.to) {
            return Err(Error::Invalid(format!("{} outside boundary", s.id)));
        }
    }
    c.plazas.sort_by_key(|s| s.id.clone());
    for p in &mut c.plazas {
        register(&p.id, &p.name)?;
        p.center.normalize()?;
        if !(1..=100000).contains(&p.radius) {
            return Err(Error::Invalid(format!(
                "{} radius must be 1..100000 m",
                p.id
            )));
        }
        p.radius *= 1000;
        let Point(x, y) = p.center;
        if [-p.radius, p.radius]
            .iter()
            .any(|r| !c.boundary.contains(Point(x + r, y + r)))
        {
            return Err(Error::Invalid(format!("{} extends outside boundary", p.id)));
        }
    }
    c.districts.sort_by_key(|d| d.id.clone());
    let mut cells = 0;
    for d in &mut c.districts {
        register(&d.id, &d.name)?;
        let mut area = d.area();
        area.normalize()?;
        d.min = area.min;
        d.max = area.max;
        if !c.boundary.contains(d.min)
            || !c.boundary.contains(d.max)
            || !(1..=64).contains(&d.columns)
            || !(1..=64).contains(&d.rows)
            || (d.max.0 - d.min.0) / d.columns < 42000
            || (d.max.1 - d.min.1) / d.rows < 32000
        {
            return Err(Error::Invalid(format!(
                "{} needs 1..64 rows and columns inside boundary and cells at least 42 × 32 m",
                d.id
            )));
        }
        cells += d.columns * d.rows;
    }
    if cells > 4096
        || c.streets.len()
            + c.districts
                .iter()
                .map(|d| (d.columns + d.rows + 2) as usize)
                .sum::<usize>()
            > 1024
    {
        return Err(Error::Invalid(
            "limit of 4096 cells and 1024 centerlines".into(),
        ));
    }
    for (i, d) in c.districts.iter().enumerate() {
        if c.districts[..i].iter().any(|o| d.area().touches(o.area())) {
            return Err(Error::Invalid(format!(
                "{} districts must be disjoint with a gap",
                d.id
            )));
        }
    }
    if !(1..=10000).contains(&c.walking_mm_s) {
        return Err(Error::Invalid("walking_mm_s must be 1..10000".into()));
    }
    c.businesses.sort_by_key(|b| b.id.clone());
    for b in &mut c.businesses {
        register(&b.id, &b.name)?;
        if b.address.as_deref().is_some_and(|s| !printable(s)) {
            return Err(Error::Invalid(format!(
                "{} requires a printable address",
                b.id
            )));
        }
        if b.building.is_some() {
            return Err(Error::Invalid(
                "use business.open for building occupancy".into(),
            ));
        }
        b.at.normalize()?;
        b.services.sort();
        if b.services.iter().any(|i| !valid(i)) || b.services.windows(2).any(|p| p[0] == p[1]) {
            return Err(Error::Invalid(format!(
                "{} requires distinct valid service names",
                b.id
            )));
        }
        if !c
            .streets
            .iter()
            .any(|s| s.id == b.street && s.kind != Kind::Railway && crate::network::on(s, b.at))
        {
            return Err(Error::Invalid(format!(
                "{} entrance must lie on authored walkable street {}",
                b.id, b.street
            )));
        }
    }
    c.policies.sort_by_key(|p| p.id.clone());
    for p in &c.policies {
        register(&p.id, "policy")?;
        if p.version != 1 || !valid(&p.destination) || p.minutes == 0 {
            return Err(Error::Invalid(format!(
                "{} requires version 1, destination and positive minutes",
                p.id
            )));
        }
    }
    crate::network::split(
        &c.streets
            .iter()
            .filter(|s| s.kind != Kind::Railway)
            .collect::<Vec<_>>(),
    )?;
    Ok(Config(c))
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct District {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoning: Option<crate::simulation::Zone>,
    pub id: Id,
    pub name: String,
    pub min: Point,
    pub max: Point,
    pub columns: i64,
    pub rows: i64,
}
impl District {
    pub fn area(&self) -> Rect {
        Rect {
            min: self.min,
            max: self.max,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Business {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub building: Option<Id>,
    pub id: Id,
    pub name: String,
    pub street: Id,
    pub at: Point,
    pub address: Option<String>,
    #[serde(default)]
    pub services: Vec<Id>,
}
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Warning,
    #[default]
    Error,
}
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    MaximumWalkTime,
}
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub id: Id,
    pub version: u16,
    pub kind: Rule,
    pub destination: Id,
    pub minutes: u16,
    #[serde(default)]
    pub severity: Severity,
}
fn speed() -> i64 {
    1300
}
