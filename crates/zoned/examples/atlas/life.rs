//! Keep successive atlas frames small by emitting changes to active rows only.
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use zoned::{network::Node, render::View, simulation::Applied, *};
#[derive(Default)]
pub struct Layer {
    previous: BTreeMap<String, Value>,
}
impl Layer {
    pub fn frame(&mut self, c: &City, batch: &[Applied]) -> Value {
        let Some(p) = &c.population else {
            return Value::Null;
        };
        let v = View::new(c.boundary);
        let xy = |point| {
            let (x, y) = v.xy(point);
            [x.round() as i32, y.round() as i32]
        };
        let mut rows = BTreeMap::new();
        let mut routes: BTreeMap<&Id, BTreeSet<&Id>> = BTreeMap::new();
        for (id, h) in p.active() {
            let home = h.home.as_ref().map(|u| &u.building);
            rows.insert(
                format!("h/{id}"),
                json!([
                    home,
                    h.grocery.destination,
                    h.grocery.seconds,
                    h.housing_reason,
                    h.grocery.reason
                ]),
            );
            for m in &h.members {
                let x = &p.citizens[m];
                rows.insert(
                    format!("p/{m}"),
                    json!([
                        x.name,
                        x.born,
                        id,
                        x.job.destination,
                        x.coffee.destination,
                        x.labor,
                        x.job.seconds
                    ]),
                );
                if let Some(home) = home {
                    for dest in [&x.job, &x.coffee, &h.grocery]
                        .iter()
                        .filter_map(|v| v.destination.as_ref())
                    {
                        routes.entry(dest).or_default().insert(home);
                    }
                }
            }
        }
        if let Some(a) = &p.commerce {
            for (id, b) in &a.households {
                rows.insert(
                    format!("q/{id}"),
                    json!([
                        b.store,
                        b.reason,
                        b.budget_cents.to_string(),
                        b.spend_cents.to_string(),
                        b.shortfall_cents.map(|v| v.to_string()),
                        b.seconds
                    ]),
                );
            }
            for (id, g) in &a.grocers {
                rows.insert(
                    format!("g/{id}"),
                    json!([
                        g.result_cents.to_string(),
                        g.sales_cents.to_string(),
                        g.baskets
                    ]),
                );
            }
        }
        let mut adj: BTreeMap<Node, Vec<_>> = BTreeMap::new();
        for e in &c.edges {
            for (a, b) in [(e.from, e.to), (e.to, e.from)] {
                adj.entry(a).or_default().push((b, e.length_mm))
            }
        }
        for (id, e) in &c.entities {
            match e {
                Entity::Building {
                    bounds, profile, ..
                } => {
                    let cap = p.frame.housing.get(id);
                    let pos = xy(Point(
                        (bounds.min.0 + bounds.max.0) / 2,
                        (bounds.min.1 + bounds.max.1) / 2,
                    ));
                    rows.insert(
                        format!("b/{id}"),
                        json!([
                            pos,
                            cap.map_or(0, |h| h.units),
                            cap.map_or(0, |h| h.capacity),
                            profile.as_ref().map(|v| &v.name)
                        ]),
                    );
                }
                Entity::Business(b) => {
                    rows.insert(
                        format!("j/{id}"),
                        json!([
                            xy(b.at),
                            p.frame.jobs.get(id).map_or(0, |j| j.positions),
                            b.name,
                            b.building
                        ]),
                    );
                    if let Some(homes) = routes.get(id)
                        && let Some(Entity::Street(s)) = c.entities.get(&b.street)
                    {
                        let target = Node(b.at, s.level);
                        let dist = network::distances(&c.edges, [target]);
                        for home in homes {
                            if let Entity::Building { frontage, door, .. } = c.entities[*home] {
                                let mut node = Node(frontage, 0);
                                let mut path = vec![xy(door), xy(frontage)];
                                while node != target {
                                    let Some(next) = adj
                                        .get(&node)
                                        .into_iter()
                                        .flatten()
                                        .filter_map(|(n, w)| {
                                            (*dist.get(n)? + w == *dist.get(&node)?).then_some(*n)
                                        })
                                        .min()
                                    else {
                                        break;
                                    };
                                    path.push(xy(next.0));
                                    node = next;
                                }
                                if node == target {
                                    rows.insert(format!("r/{home}/{id}"), json!(path));
                                }
                            }
                        }
                    }
                }
                _ => (),
            }
        }
        let events: Vec<_> = batch
            .iter()
            .filter_map(|e| e.population.as_ref())
            .flat_map(|d| &d.events)
            .filter(|e| !e.kind.ends_with("route"))
            .map(|e| json!([e.year, e.subject, e.kind, e.before, e.after, e.cause]))
            .collect();
        let mut delta: BTreeMap<_, _> = rows
            .iter()
            .filter(|(k, val)| self.previous.get(*k) != Some(*val))
            .collect();
        for k in self.previous.keys() {
            if !rows.contains_key(k) {
                delta.insert(k, &Value::Null);
            }
        }
        let s = p.stats();
        let data = json!({"delta":delta,"events":events,"summary":format!("{} residents  ·  {} households  ·  {} employed  ·  {} vacant units  ·  {} unhoused households  ·  {} within {} min of groceries",s.residents,s.households,s.employed,s.vacant,s.unhoused,s.within_target,p.frame.walking_minutes)});
        self.previous = rows;
        data
    }
}
