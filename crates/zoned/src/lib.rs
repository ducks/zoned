//! Offline spatial compiler. Start with [parse] and [compile].
mod config;
pub mod generation;
pub mod network;
pub mod planning;
pub mod policy;
pub mod render;
pub use config::*;
use serde::Serialize;
use std::collections::BTreeMap;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ALGORITHM: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Schema(#[from] toml::de::Error),
    #[error("{0}")]
    Invalid(String),
}
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Entity {
    Street(Street),
    Business(Business),
    District(District),
    Block {
        district: Id,
        bounds: Rect,
    },
    Parcel {
        block: Id,
        bounds: Rect,
        reserved_by: Option<Id>,
    },
    Building {
        parcel: Id,
        bounds: Rect,
        door: Point,
        frontage: Point,
    },
    Plaza(Plaza),
}
#[derive(Serialize, Debug)]
pub struct City {
    pub walking_mm_s: i64,
    pub policies: Vec<Policy>,
    pub edges: Vec<network::Edge>,
    pub algorithm: u32,
    pub coordinates: &'static str,
    pub city: Municipality,
    pub boundary: Rect,
    pub entities: BTreeMap<Id, Entity>,
}
pub fn compile(input: Config) -> Result<City> {
    let mut entities = BTreeMap::new();
    for s in input.streets {
        entities.insert(s.id.clone(), Entity::Street(s));
    }
    for p in input.plazas {
        entities.insert(p.id.clone(), Entity::Plaza(p));
    }
    generation::generate(input.districts, input.city.seed, &mut entities);
    for b in input.businesses {
        entities.insert(b.id.clone(), Entity::Business(b));
    }
    let edges = network::construct(&entities)?;
    Ok(City {
        edges,
        walking_mm_s: input.walking_mm_s,
        policies: input.policies,
        algorithm: ALGORITHM,
        coordinates: "local-east-north-mm",
        city: input.city,
        boundary: input.boundary,
        entities,
    })
}

pub fn json(value: &impl Serialize) -> String {
    let mut s = serde_json::to_string_pretty(value).expect("serializable model");
    s.push('\n');
    s
}
pub fn snapshot(city: &City) -> String {
    #[derive(Serialize)]
    struct Snapshot<'a> {
        #[serde(flatten)]
        city: &'a City,
        reports: Vec<policy::Report>,
    }
    json(&Snapshot {
        city,
        reports: policy::evaluate(city),
    })
}
pub fn artifacts(city: &City) -> BTreeMap<&'static str, String> {
    let mut files = BTreeMap::from([
        ("city.json", snapshot(city)),
        ("map.svg", render::svg(city)),
    ]);
    files.insert("report.json", json(&policy::evaluate(city)));
    let hashes: BTreeMap<_, _> = files
        .iter()
        .map(|(k, v)| (*k, blake3::hash(v.as_bytes()).to_string()))
        .collect();
    files.insert(
        "manifest.json",
        json(&serde_json::json!({"compiler":VERSION,"algorithm":ALGORITHM,"blake3":hashes})),
    );
    files
}
