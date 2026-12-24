use super::*;
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    NotYetCreated,
    Active,
    Demolished,
    Closed,
    Removed,
    Repealed,
}
#[derive(Serialize)]
pub struct History<'a> {
    pub id: Id,
    pub as_of: Year,
    pub status: Status,
    pub in_genesis: bool,
    pub created: Option<Year>,
    pub retired: Option<Year>,
    pub events: Vec<&'a Applied>,
}
impl Archive {
    pub fn history(&self, id: &Id, year: Year) -> SimResult<History<'_>> {
        self.check(year)?;
        let genesis = self.genesis();
        let in_genesis = genesis.entities.contains_key(id)
            || genesis.policies.iter().any(|p| p.id == *id)
            || genesis.city.id == *id;
        let mut known = in_genesis;
        let mut h = History {
            id: id.clone(),
            as_of: year,
            in_genesis,
            status: if in_genesis {
                Status::Active
            } else {
                Status::NotYetCreated
            },
            created: None,
            retired: None,
            events: vec![],
        };
        for e in self.timeline() {
            if let Some(ch) = e.changes.get(id) {
                known = true;
                if e.year <= year {
                    if ch.creates() {
                        h.created = Some(e.year);
                        h.status = Status::Active
                    }
                    if ch.removes() {
                        h.retired = Some(e.year);
                        h.status = match e.kind.as_str() {
                            "building.demolish" => Status::Demolished,
                            "business.close" => Status::Closed,
                            "policy.repeal" => Status::Repealed,
                            _ => Status::Removed,
                        }
                    }
                }
            }
            if e.year <= year && e.affected.contains(id) {
                h.events.push(e)
            }
        }
        if !known {
            return Err(Invalid(format!("unknown entity {id} in committed history")));
        }
        Ok(h)
    }
    pub fn diff(&self, from: Year, to: Year) -> SimResult<planning::Changes> {
        if from > to {
            return Err(Invalid("expected from <= to".into()));
        }
        let a = snapshot(&self.state_at(from)?);
        let b = snapshot(&self.state_at(to)?);
        Ok(planning::diff(Some(&a), &b)?)
    }
}
#[derive(Serialize)]
pub struct Stats {
    pub year: Year,
    pub buildings: usize,
    pub businesses: usize,
    pub streets: usize,
    pub railways: usize,
    pub districts: usize,
    pub plazas: usize,
    pub edges: usize,
    pub policies: Vec<policy::Report>,
}
impl Stats {
    pub fn measure(year: Year, city: &City) -> Self {
        let mut s = Self {
            year,
            buildings: 0,
            businesses: 0,
            streets: 0,
            railways: 0,
            districts: 0,
            plazas: 0,
            edges: city.edges.len(),
            policies: policy::evaluate(city),
        };
        for e in city.entities.values() {
            match e {
                Entity::Business(_) => s.businesses += 1,
                Entity::Building { .. } => s.buildings += 1,
                Entity::District(_) => s.districts += 1,
                Entity::Street(st) if st.kind == Kind::Railway => s.railways += 1,
                Entity::Street(_) => s.streets += 1,
                Entity::Plaza(_) => s.plazas += 1,
                _ => (),
            }
        }
        s
    }
}
