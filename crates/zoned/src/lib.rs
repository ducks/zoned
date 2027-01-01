//! Offline spatial compiler. Start with [parse] and [compile].
mod config;
pub mod generation;
pub mod network;
pub mod planning;
pub mod policy;
pub mod population;
pub mod render;
pub mod simulation;
pub use config::*;
use serde::{Deserialize, Serialize};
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

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<simulation::Profile>,
        parcel: Id,
        bounds: Rect,
        door: Point,
        frontage: Point,
    },
    Plaza(Plaza),
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct City {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub population: Option<population::State>,
    pub walking_mm_s: i64,
    pub policies: Vec<Policy>,
    pub edges: Vec<network::Edge>,
    pub algorithm: u32,
    pub coordinates: String,
    pub city: Municipality,
    pub boundary: Rect,
    pub entities: BTreeMap<Id, Entity>,
}
/// Generate lots, footprints and street centerlines without routing.
pub fn generate(config: &Config) -> BTreeMap<Id, Entity> {
    let input = &config.0;
    let mut entities = BTreeMap::new();
    for s in input.streets.iter().cloned() {
        entities.insert(s.id.clone(), Entity::Street(s));
    }
    for p in input.plazas.iter().cloned() {
        entities.insert(p.id.clone(), Entity::Plaza(p));
    }
    generation::generate(input.districts.clone(), input.city.seed, &mut entities);
    for b in input.businesses.iter().cloned() {
        entities.insert(b.id.clone(), Entity::Business(b));
    }
    entities
}
pub fn compile(config: Config) -> Result<City> {
    let entities = generate(&config);
    generation::validate_footprints(&entities)?;
    let input = config.0;
    let edges = network::construct(&entities)?;
    let mut city = City {
        population: None,
        edges,
        walking_mm_s: input.walking_mm_s,
        policies: input.policies,
        algorithm: ALGORITHM,
        coordinates: "local-east-north-mm".into(),
        city: input.city,
        boundary: input.boundary,
        entities,
    };
    if input.simulation.is_none()
        && let Some(spec) = input.population
    {
        spec.check_targets(city.entities.iter())?;
        if let Some(terms) = &spec.commerce {
            let ids = city
                .entities
                .iter()
                .filter_map(|(id, e)| match e {
                    Entity::Business(b) if b.services.iter().any(|s| s.0 == "grocery") => Some(id),
                    _ => None,
                })
                .collect();
            terms.check_targets(&ids, &ids)?;
        }
        population::advance(&city, &spec, spec.reference_year, &[])?.apply(&mut city)?;
    }
    Ok(city)
}

pub fn json(value: &impl Serialize) -> String {
    let mut s = serde_json::to_string_pretty(value).expect("serializable model");
    s.push('\n');
    s
}
pub fn snapshot(city: &City) -> String {
    with_reports(city, &policy::evaluate(city))
}
fn with_reports(city: &City, reports: &[policy::Report]) -> String {
    #[derive(Serialize)]
    struct Snapshot<'a> {
        #[serde(flatten)]
        city: &'a City,
        reports: &'a [policy::Report],
    }
    json(&Snapshot { city, reports })
}
pub fn artifacts(city: &City) -> BTreeMap<&'static str, String> {
    let reports = policy::evaluate(city);
    let mut files = BTreeMap::from([
        ("city.json", with_reports(city, &reports)),
        ("map.svg", render::svg(city)),
    ]);
    files.insert("report.json", json(&reports));
    if let Some(p) = &city.population {
        if let Some(a) = &p.commerce {
            files.insert("commerce-report.json", json(&a.report(p.frame.year)));
        }
        files.insert("population-report.json", json(&p.stats()));
    }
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
