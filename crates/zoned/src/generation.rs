//! Grid rule v1. Every residential lot faces a horizontal street.
use crate::*;
impl Rect {
    pub fn touches(self, b: Self) -> bool {
        self.min.0 <= b.max.0
            && self.max.0 >= b.min.0
            && self.min.1 <= b.max.1
            && self.max.1 >= b.min.1
    }
    pub(crate) fn inset(self, d: i64) -> Self {
        Self {
            min: Point(self.min.0 + d, self.min.1 + d),
            max: Point(self.max.0 - d, self.max.1 - d),
        }
    }
    // Separating axes are X, Y and the segment normal.
    pub fn reserved(self, s: &Street) -> bool {
        let b = self.inset(-5000);
        let (Point(x, y), Point(u, v)) = (s.from, s.to);
        if !b.touches(Rect {
            min: Point(x.min(u), y.min(v)),
            max: Point(x.max(u), y.max(v)),
        }) {
            return false;
        }
        let sides = [
            b.min,
            b.max,
            Point(b.min.0, b.max.1),
            Point(b.max.0, b.min.1),
        ]
        .map(|Point(a, h)| (u - x) * (h - y) - (v - y) * (a - x));
        sides.iter().any(|&d| d <= 0) && sides.iter().any(|&d| d >= 0)
    }
    pub(crate) fn hits(self, p: &Plaza) -> bool {
        let Point(x, y) = p.center;
        (x - x.clamp(self.min.0, self.max.0)).pow(2) + (y - y.clamp(self.min.1, self.max.1)).pow(2)
            <= p.radius.pow(2)
    }
}
fn axis(a: i64, b: i64, n: i64) -> Vec<i64> {
    (0..=n).map(|i| a + (b - a) * i / n).collect()
}

pub(crate) fn generate(districts: Vec<District>, seed: u64, out: &mut BTreeMap<Id, Entity>) {
    let reservations = out.clone();
    for d in districts {
        let xs = axis(d.min.0, d.max.0, d.columns);
        let ys = axis(d.min.1, d.max.1, d.rows);
        for (axis, coords) in [("x", &xs), ("y", &ys)] {
            for (i, &z) in coords.iter().enumerate() {
                let id = Id(format!("{}:{axis}:{i}", d.id));
                let (from, to) = if axis == "x" {
                    (Point(z, d.min.1), Point(z, d.max.1))
                } else {
                    (Point(d.min.0, z), Point(d.max.0, z))
                };
                out.insert(
                    id.clone(),
                    Entity::Street(Street {
                        id,
                        name: format!("{} {axis}{i}", d.name),
                        from,
                        to,
                        kind: Kind::Pedestrian,
                        level: 0,
                        generated_by: Some(d.id.clone()),
                    }),
                );
            }
        }
        for (i, x) in xs.windows(2).enumerate() {
            for (j, y) in ys.windows(2).enumerate() {
                let block = Id(format!("{}:block:{i}:{j}", d.id));
                let bounds = Rect {
                    min: Point(x[0], y[0]),
                    max: Point(x[1], y[1]),
                }
                .inset(6000);
                out.insert(
                    block.clone(),
                    Entity::Block {
                        district: d.id.clone(),
                        bounds,
                    },
                );
                for (a, w) in axis(bounds.min.0, bounds.max.0, 3).windows(2).enumerate() {
                    for (b, h) in axis(bounds.min.1, bounds.max.1, 2).windows(2).enumerate() {
                        let parcel = Id(format!("{block}:lot:{a}:{b}"));
                        let lot = Rect {
                            min: Point(w[0], h[0]),
                            max: Point(w[1], h[1]),
                        };
                        let reserved_by = reservations.values().find_map(|e| match e {
                            Entity::Street(s) if s.generated_by.is_none() && lot.reserved(s) => {
                                Some(s.id.clone())
                            }
                            Entity::Plaza(p) if lot.hits(p) => Some(p.id.clone()),
                            _ => None,
                        });
                        let free = reserved_by.is_none();
                        out.insert(
                            parcel.clone(),
                            Entity::Parcel {
                                block: block.clone(),
                                bounds: lot,
                                reserved_by,
                            },
                        );
                        if free {
                            let id = Id(format!("{parcel}:home"));
                            let bytes = blake3::hash(format!("grid-v1/{seed}/{id}").as_bytes());
                            let setback = 1500 + 10 * i64::from(bytes.as_bytes()[0]);
                            let mut bounds = lot.inset(setback);
                            // Extra side yards and rear gardens scale with available space.
                            let side = (bounds.max.0 - bounds.min.0)
                                * i64::from(bytes.as_bytes()[1])
                                / 1600;
                            bounds.min.0 += side;
                            bounds.max.0 -= side;
                            let rear = (bounds.max.1 - bounds.min.1)
                                * i64::from(bytes.as_bytes()[2])
                                / 800;
                            if b == 0 {
                                bounds.max.1 -= rear
                            } else {
                                bounds.min.1 += rear
                            }
                            let mid = (w[0] + w[1]) / 2;
                            let door = Point(mid, if b == 0 { bounds.min.1 } else { bounds.max.1 });
                            out.insert(
                                id,
                                Entity::Building {
                                    profile: None,
                                    parcel,
                                    bounds,
                                    door,
                                    frontage: Point(mid, y[b]),
                                },
                            );
                        }
                    }
                }
            }
        }
        out.insert(d.id.clone(), Entity::District(d));
    }
}

/// Check footprint containment independently of construction, including for
/// clients editing the generated collection before network construction.
pub fn validate_footprints(entities: &BTreeMap<Id, Entity>) -> Result<()> {
    for (id, e) in entities {
        if let Entity::Building { parcel, bounds, .. } = e {
            let Some(Entity::Parcel {
                bounds: lot,
                reserved_by: None,
                ..
            }) = entities.get(parcel)
            else {
                return Err(Error::Invalid(format!(
                    "{id} needs an unreserved parcel, got {parcel}"
                )));
            };
            if bounds.min.0 >= bounds.max.0
                || bounds.min.1 >= bounds.max.1
                || !lot.contains(bounds.min)
                || !lot.contains(bounds.max)
            {
                return Err(Error::Invalid(format!(
                    "{id} footprint must have positive area inside {parcel}"
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outside_parcel() {
        let mut entities = crate::generate(
            &parse(include_str!("../../../examples/connected/Zoned.toml")).unwrap(),
        );
        let home = entities
            .values_mut()
            .find_map(|e| match e {
                Entity::Building { bounds, .. } => Some(bounds),
                _ => None,
            })
            .unwrap();
        home.min.0 -= 100_000;
        assert!(
            validate_footprints(&entities)
                .unwrap_err()
                .to_string()
                .contains("inside")
        );
    }
}
