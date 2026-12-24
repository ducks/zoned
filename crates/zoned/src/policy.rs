//! Version 1 walking policy. Each home contributes exactly one observation.
use crate::{
    network::{Node, distances},
    *,
};
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pass,
    Fail,
    Unevaluated,
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub policy: Policy,
    pub status: Status,
    pub explanation: String,
    pub walking_mm_s: i64,
    pub assumptions: &'static str,
    pub origins: usize,
    pub reachable: usize,
    pub within: usize,
    pub violating: usize,
    pub unreachable: usize,
    pub coverage_percent: Option<f64>,
    pub worst_reachable_seconds: Option<i64>,
    pub affected: Vec<Id>,
    pub distances_mm: BTreeMap<Id, Option<i64>>,
}
impl Report {
    pub fn blocks(&self) -> bool {
        self.policy.severity == Severity::Error && self.status != Status::Pass
    }
}
pub fn evaluate(c: &City) -> Vec<Report> {
    c.policies.iter().map(|p| walk(c, p)).collect()
}
fn walk(c: &City, p: &Policy) -> Report {
    let sources = c.entities.values().filter_map(|e| {
        if let Entity::Business(b) = e
            && b.services.contains(&p.destination)
            && let Entity::Street(s) = &c.entities[&b.street]
        {
            Some(Node(b.at, s.level))
        } else {
            None
        }
    });
    let best = distances(&c.edges, sources);
    let limit = i64::from(p.minutes) * 60 * c.walking_mm_s;
    let mut distances_mm = BTreeMap::new();
    let mut affected = vec![];
    for (id, e) in &c.entities {
        if let Entity::Building {
            door,
            frontage,
            profile,
            ..
        } = e
            && profile
                .as_ref()
                .is_none_or(|p| p.usage == simulation::Use::Residential)
        {
            let d = best
                .get(&Node(*frontage, 0))
                .map(|n| n + (door.1 - frontage.1).abs());
            if d.is_none_or(|n| n > limit) {
                affected.push(id.clone())
            }
            distances_mm.insert(id.clone(), d);
        }
    }
    let origins = distances_mm.len();
    let reachable = distances_mm.values().flatten().count();
    let within = origins - affected.len();
    let status = if origins == 0 {
        Status::Unevaluated
    } else if affected.is_empty() {
        Status::Pass
    } else {
        Status::Fail
    };
    let explanation = if origins == 0 {
        "No residential buildings to evaluate".into()
    } else {
        format!(
            "{within} of {origins} homes can reach {} within {} minutes",
            p.destination, p.minutes
        )
    };
    Report {
        policy: p.clone(),
        status,
        explanation,
        walking_mm_s: c.walking_mm_s,
        assumptions: "One origin per home, door to frontage plus shortest bidirectional walk to a service entrance, no delay",
        origins,
        reachable,
        within,
        violating: affected.len(),
        unreachable: origins - reachable,
        coverage_percent: (origins > 0).then(|| (within * 10000 / origins) as f64 / 100.0),
        worst_reachable_seconds: distances_mm
            .values()
            .flatten()
            .max()
            .map(|d| (d + c.walking_mm_s - 1) / c.walking_mm_s),
        affected,
        distances_mm,
    }
}
