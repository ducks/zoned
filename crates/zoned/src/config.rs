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
    #[serde(skip_deserializing)]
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

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Config {
    schema_version: u32,
    pub(crate) city: Municipality,
    pub(crate) boundary: Rect,
    #[serde(default)]
    pub(crate) streets: Vec<Street>,
    #[serde(default)]
    pub(crate) plazas: Vec<Plaza>,
}
fn valid(id: &Id) -> bool {
    !id.0.is_empty()
        && id
            .0
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
pub fn parse(source: &str) -> Result<Config> {
    let mut c: Config = toml::from_str(source)?;
    if c.schema_version != 1 {
        return Err(Error::Invalid("expected schema_version = 1".into()));
    }
    c.boundary.normalize()?;
    let mut ids = BTreeSet::new();
    let mut register = |id: &Id, name: &str| -> Result<()> {
        if !valid(id) || name.trim().is_empty() || name.chars().any(char::is_control) {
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
    c.streets.sort_by_key(|s| s.id.clone());
    for s in &mut c.streets {
        register(&s.id, &s.name)?;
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
    Ok(c)
}
