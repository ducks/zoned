//! Resolve against the previous event's result. Replay consumes only concrete writes.
use super::*;
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    Create { entity: Entity },
    Replace { entity: Entity },
    Remove,
    Enact { policy: Policy },
    Update { policy: Policy },
    Repeal,
}
impl Change {
    pub(super) fn creates(&self) -> bool {
        matches!(self, Self::Create { .. } | Self::Enact { .. })
    }
    pub(super) fn removes(&self) -> bool {
        matches!(self, Self::Remove | Self::Repeal)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Applied {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub population: Option<Box<population::Delta>>,
    pub schema: u32,
    pub sequence: u64,
    pub year: Year,
    pub priority: i32,
    pub id: Id,
    pub source: String,
    pub kind: String,
    pub description: Option<String>,
    pub summary: String,
    pub definition: String,
    pub affected: BTreeSet<Id>,
    pub changes: BTreeMap<Id, Change>,
}
impl Applied {
    pub(super) fn apply(&self, c: &mut City) -> SimResult<()> {
        if let Some(d) = &self.population {
            d.apply(c)?;
        }
        for (id, change) in &self.changes {
            let exists = c.entities.contains_key(id) || c.policies.iter().any(|p| p.id == *id);
            if exists == change.creates() {
                return Err(Failure::Corrupt(format!(
                    "event {} has conflicting operation on {id}",
                    self.id
                )));
            }
            match change {
                Change::Create { entity } | Change::Replace { entity } => {
                    c.entities.insert(id.clone(), entity.clone());
                }
                Change::Remove => {
                    c.entities.remove(id);
                }
                Change::Enact { policy } | Change::Update { policy } => {
                    c.policies.retain(|p| p.id != *id);
                    c.policies.push(policy.clone());
                    c.policies.sort_by(|a, b| a.id.cmp(&b.id));
                }
                Change::Repeal => c.policies.retain(|p| p.id != *id),
            }
        }
        Ok(())
    }
}
fn lookup<'a>(c: &'a City, id: &Id) -> SimResult<&'a Entity> {
    c.entities.get(id).ok_or_else(|| {
        Invalid(format!(
            "{id} is absent. Check ID and priority or create it first"
        ))
    })
}
fn entrance(c: &City, id: &Id) -> SimResult<(Id, Point)> {
    let Entity::Building {
        frontage, profile, ..
    } = lookup(c, id)?
    else {
        return Err(Invalid(format!("{id} is not a building")));
    };
    if profile.as_ref().is_none_or(|p| p.usage == Use::Residential) {
        return Err(Invalid(format!(
            "change residential use of {id} before opening a business"
        )));
    }
    c.entities
        .values()
        .find_map(|e| match e {
            Entity::Street(s)
                if s.generated_by.is_some() && s.from.1 == s.to.1 && network::on(s, *frontage) =>
            {
                Some((s.id.clone(), *frontage))
            }
            _ => None,
        })
        .ok_or_else(|| Invalid(format!("no frontage street at {id}")))
}
fn vacant(c: &City, id: &Id) -> SimResult<()> {
    let occupants: Vec<_> = c
        .entities
        .values()
        .filter_map(|e| match e {
            Entity::Business(b) if b.building.as_ref() == Some(id) => Some(b.id.to_string()),
            _ => None,
        })
        .collect();
    if !occupants.is_empty() {
        return Err(Invalid(format!(
            "{id} is occupied. Close or relocate {} first",
            occupants.join(", ")
        )));
    }
    Ok(())
}
fn check_zone(c: &City, block: &Id, usage: Use) -> SimResult<()> {
    let Entity::Block { district, .. } = lookup(c, block)? else {
        return Err(Invalid(format!("invalid block {block}")));
    };
    let Entity::District(d) = lookup(c, district)? else {
        return Err(Invalid(format!("invalid district {district}")));
    };
    if matches!(
        (d.zoning, usage),
        (Some(Zone::Residential), Use::Industrial | Use::Commercial)
            | (Some(Zone::Commercial), Use::Industrial)
            | (Some(Zone::Industrial), Use::Residential)
    ) {
        return Err(Invalid(format!(
            "{usage:?} prohibited by zoning in {district}"
        )));
    }
    Ok(())
}
fn related(e: &Entity, ids: &mut BTreeSet<Id>) {
    match e {
        Entity::Business(b) => {
            ids.extend(b.building.clone());
            ids.insert(b.street.clone());
        }
        Entity::Building { parcel, .. } => {
            ids.insert(parcel.clone());
        }
        Entity::Street(s) => ids.extend(s.generated_by.clone()),
        Entity::Block { district, .. } => {
            ids.insert(district.clone());
        }
        Entity::Parcel { block, .. } => {
            ids.insert(block.clone());
        }
        _ => (),
    }
}
/// Reuse schema 1 normalization for authored geometry, without regenerating the world.
fn normalize(c: &City, action: &Action) -> SimResult<config::Input> {
    let meters = |p: Point| Point(p.0 / 1000, p.1 / 1000);
    let mut raw = config::Input {
        commerce: None,
        schema_version: 1,
        simulation: None,
        population: None,
        walking_mm_s: c.walking_mm_s,
        city: c.city.clone(),
        boundary: Rect {
            min: meters(c.boundary.min),
            max: meters(c.boundary.max),
        },
        districts: vec![],
        plazas: vec![],
        streets: vec![],
        businesses: vec![],
        policies: vec![],
    };
    match action {
        Action::Establish { district, .. } => raw.districts.push(district.clone()),
        Action::StreetAdd { street } | Action::StreetEdit { street } => {
            raw.streets.push(street.clone())
        }
        Action::PlazaAdd { plaza } => raw.plazas.push(plaza.clone()),
        Action::Enact { policy } | Action::Update { policy } => raw.policies.push(policy.clone()),
        _ => (),
    }
    Ok(config::validate(raw)?.0)
}
// Recompute only parcel reservations when authored corridors or plazas change.
fn reservations(c: &City, writes: &mut BTreeMap<Id, Change>, id: &Id) -> SimResult<()> {
    let mut obstacles: BTreeMap<_, _> = c
        .entities
        .iter()
        .filter(|(key, e)| {
            *key != id
                && matches!(
                    e,
                    Entity::Plaza(_)
                        | Entity::Street(Street {
                            generated_by: None,
                            ..
                        })
                )
        })
        .collect();
    if let Some(Change::Create { entity } | Change::Replace { entity }) = writes.get(id) {
        obstacles.insert(id, entity);
    }
    let mut updates = vec![];
    for (key, e) in &c.entities {
        if let Entity::Parcel {
            block,
            bounds,
            reserved_by,
        } = e
        {
            let new = obstacles.iter().find_map(|(&k, e)| match e {
                Entity::Street(s) if bounds.reserved(s) => Some(k.clone()),
                Entity::Plaza(p) if bounds.hits(p) => Some(k.clone()),
                _ => None,
            });
            if &new != reserved_by {
                if new.is_some()
                    && c.entities
                        .values()
                        .any(|e| matches!(e,Entity::Building{parcel,..} if parcel==key))
                {
                    return Err(Invalid(format!(
                        "reservation {id} crosses occupied lot {key}. Clear the lot first"
                    )));
                }
                updates.push((
                    key.clone(),
                    Change::Replace {
                        entity: Entity::Parcel {
                            block: block.clone(),
                            bounds: *bounds,
                            reserved_by: new,
                        },
                    },
                ))
            }
        }
    }
    writes.extend(updates);
    Ok(())
}

pub(super) fn resolve(
    c: &City,
    s: &Scheduled,
    sequence: u64,
    seed: u64,
    used: &BTreeSet<Id>,
) -> SimResult<Applied> {
    use Action::*;
    let a = &s.event.action;
    let raw = normalize(c, a)?;
    let mut changes = BTreeMap::new();
    let mut affected = BTreeSet::new();
    let mut obstacle = None;
    let summary = match a {
        Milestone { title, entity } => {
            if !printable(title) {
                return Err(Invalid("provide a milestone title".into()));
            }
            if let Some(id) = entity {
                if !used.contains(id)
                    && !c.entities.contains_key(id)
                    && !c.policies.iter().any(|p| p.id == *id)
                {
                    return Err(Invalid(format!("unknown subject {id}")));
                }
                affected.insert(id.clone());
            }
            title.clone()
        }
        Establish { homes, .. } => {
            let d = &raw.districts[0];
            if c.entities
                .values()
                .any(|e| matches!(e,Entity::District(old) if d.area().touches(old.area())))
            {
                return Err(Invalid(format!("{} touches an existing district", d.id)));
            }
            if *homes && d.zoning == Some(Zone::Industrial) {
                return Err(Invalid("industrial districts cannot generate homes".into()));
            }
            let mut out = c
                .entities
                .iter()
                .filter(|(_, e)| {
                    matches!(
                        e,
                        Entity::Plaza(_)
                            | Entity::Street(Street {
                                generated_by: None,
                                ..
                            })
                    )
                })
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            if used.contains(&d.id)
                || c.entities.contains_key(&d.id)
                || c.policies.iter().any(|p| p.id == d.id)
            {
                return Err(Invalid(format!("duplicate or retired district {}", d.id)));
            }
            generation::generate(vec![d.clone()], seed, &mut out);
            for (key, entity) in out {
                if (!*homes && matches!(entity, Entity::Building { .. }))
                    || c.entities.contains_key(&key)
                {
                    continue;
                }
                changes.insert(key, Change::Create { entity });
            }
            format!("Established {}", d.name)
        }
        Rezone { district, zoning } => {
            let Entity::District(mut d) = lookup(c, district)?.clone() else {
                return Err(Invalid(format!("{district} is not a district")));
            };
            d.zoning = Some(*zoning);
            changes.insert(
                district.clone(),
                Change::Replace {
                    entity: Entity::District(d),
                },
            );
            format!("Rezoned {district} to {zoning:?}")
        }
        Construct {
            id,
            parcel,
            profile,
        } => {
            if !valid(id) || !printable(&profile.name) {
                return Err(Invalid(format!("invalid building ID or name {id}")));
            }
            let Entity::Parcel {
                block,
                bounds: lot,
                reserved_by: None,
            } = lookup(c, parcel)?
            else {
                return Err(Invalid(format!("need an unreserved lot at {parcel}")));
            };
            check_zone(c, block, profile.usage)?;
            if c.entities
                .values()
                .any(|e| matches!(e,Entity::Building{parcel:p,..} if p==parcel))
            {
                return Err(Invalid(format!("{parcel} already developed")));
            }
            let Entity::Block { bounds: b, .. } = lookup(c, block)? else {
                return Err(Invalid(format!("unknown block {block}")));
            };
            let south = b.min.1 == lot.min.1;
            let bounds = lot.inset(2000);
            let x = (bounds.min.0 + bounds.max.0) / 2;
            let door = Point(x, if south { bounds.min.1 } else { bounds.max.1 });
            let frontage = Point(
                x,
                if south {
                    b.min.1 - 6000
                } else {
                    b.max.1 + 6000
                },
            );
            changes.insert(
                id.clone(),
                Change::Create {
                    entity: Entity::Building {
                        parcel: parcel.clone(),
                        bounds,
                        door,
                        frontage,
                        profile: Some(profile.clone()),
                    },
                },
            );
            format!("Constructed {}", profile.name)
        }
        ChangeUse { building, usage } => {
            let mut e = lookup(c, building)?.clone();
            let Entity::Building {
                profile, parcel, ..
            } = &mut e
            else {
                return Err(Invalid(format!("{building} is not a building")));
            };
            if *usage == Use::Residential {
                vacant(c, building)?
            }
            if let Entity::Parcel { block, .. } = lookup(c, parcel)? {
                check_zone(c, block, *usage)?
            }
            profile
                .get_or_insert(Profile {
                    name: building.to_string(),
                    usage: *usage,
                })
                .usage = *usage;
            changes.insert(building.clone(), Change::Replace { entity: e });
            format!("Converted {building} to {usage:?}")
        }
        Demolish { building } => {
            if !matches!(lookup(c, building)?, Entity::Building { .. }) {
                return Err(Invalid(format!("{building} is not a building")));
            }
            vacant(c, building)?;
            changes.insert(building.clone(), Change::Remove);
            format!("Demolished {building}")
        }
        Rename { entity, name } => {
            if !printable(name) {
                return Err(Invalid("provide a printable name".into()));
            }
            let mut e = lookup(c, entity)?.clone();
            let old = match &mut e {
                Entity::Street(s) => &mut s.name,
                Entity::Business(b) => &mut b.name,
                Entity::District(d) => &mut d.name,
                Entity::Plaza(p) => &mut p.name,
                Entity::Building { profile, .. } => {
                    &mut profile
                        .get_or_insert(Profile {
                            name: entity.to_string(),
                            usage: Use::Residential,
                        })
                        .name
                }
                _ => return Err(Invalid(format!("{entity} has no name"))),
            };
            *old = name.clone();
            changes.insert(entity.clone(), Change::Replace { entity: e });
            format!("Renamed {entity} to {name}")
        }
        Open {
            id,
            name,
            building,
            services,
            address,
        } => {
            if !valid(id)
                || !printable(name)
                || services.iter().any(|i| !valid(i))
                || services.windows(2).any(|p| p[0] == p[1])
                || address.as_deref().is_some_and(|s| !printable(s))
            {
                return Err(Invalid(format!(
                    "invalid business {id}, name, address or services"
                )));
            }
            let (street, at) = entrance(c, building)?;
            let b = Business {
                id: id.clone(),
                name: name.clone(),
                building: Some(building.clone()),
                street,
                at,
                services: services.clone(),
                address: address.clone(),
            };
            changes.insert(
                id.clone(),
                Change::Create {
                    entity: Entity::Business(b),
                },
            );
            format!("Opened {name} in {building}")
        }
        Close { business } => {
            let Entity::Business(b) = lookup(c, business)? else {
                return Err(Invalid(format!("{business} is not a business")));
            };
            changes.insert(business.clone(), Change::Remove);
            format!("Closed {}", b.name)
        }
        Relocate {
            business,
            building,
            address,
        } => {
            let Entity::Business(mut b) = lookup(c, business)?.clone() else {
                return Err(Invalid(format!("{business} is not a business")));
            };
            if address.as_deref().is_some_and(|s| !printable(s)) {
                return Err(Invalid("invalid address".into()));
            }
            (b.street, b.at) = entrance(c, building)?;
            b.building = Some(building.clone());
            b.address = address.clone();
            changes.insert(
                business.clone(),
                Change::Replace {
                    entity: Entity::Business(b),
                },
            );
            format!("Moved {business} to {building}")
        }
        StreetAdd { .. } | StreetEdit { .. } => {
            let st = &raw.streets[0];
            let entity = Entity::Street(st.clone());
            let change = if matches!(a, StreetEdit { .. }) {
                if !matches!(
                    lookup(c, &st.id)?,
                    Entity::Street(Street {
                        generated_by: None,
                        ..
                    })
                ) {
                    return Err(Invalid(format!("{} must be an authored street", st.id)));
                }
                Change::Replace { entity }
            } else {
                Change::Create { entity }
            };
            changes.insert(st.id.clone(), change);
            obstacle = Some(&st.id);
            format!(
                "{} {}",
                if matches!(a, StreetAdd { .. }) {
                    "Built"
                } else {
                    "Modified"
                },
                st.name
            )
        }
        StreetRemove { street } => {
            if !matches!(
                lookup(c, street)?,
                Entity::Street(Street {
                    generated_by: None,
                    ..
                })
            ) {
                return Err(Invalid(format!(
                    "cannot remove generated frontage or non-street {street}"
                )));
            }
            changes.insert(street.clone(), Change::Remove);
            obstacle = Some(street);
            format!("Removed {street}")
        }
        PlazaAdd { .. } => {
            let p = &raw.plazas[0];
            changes.insert(
                p.id.clone(),
                Change::Create {
                    entity: Entity::Plaza(p.clone()),
                },
            );
            obstacle = Some(&p.id);
            format!("Established {}", p.name)
        }
        PlazaRemove { plaza } => {
            if !matches!(lookup(c, plaza)?, Entity::Plaza(_)) {
                return Err(Invalid(format!("{plaza} is not a plaza")));
            }
            changes.insert(plaza.clone(), Change::Remove);
            obstacle = Some(plaza);
            format!("Removed {plaza}")
        }
        Enact { policy } | Update { policy } => {
            let change = if matches!(a, Enact { .. }) {
                Change::Enact {
                    policy: policy.clone(),
                }
            } else {
                if !c.policies.iter().any(|p| p.id == policy.id) {
                    return Err(Invalid(format!("no policy {}", policy.id)));
                }
                Change::Update {
                    policy: policy.clone(),
                }
            };
            changes.insert(policy.id.clone(), change);
            format!(
                "{} {} · {} minutes to {}",
                if matches!(a, Enact { .. }) {
                    "Enacted"
                } else {
                    "Updated"
                },
                policy.id,
                policy.minutes,
                policy.destination
            )
        }
        Repeal { policy } => {
            if !c.policies.iter().any(|p| p.id == *policy) {
                return Err(Invalid(format!("no active policy {policy}")));
            }
            changes.insert(policy.clone(), Change::Repeal);
            format!("Repealed {policy}")
        }
    };
    if let Some(id) = obstacle {
        reservations(c, &mut changes, id)?;
    }
    for (id, ch) in &changes {
        if ch.creates() && used.contains(id) {
            return Err(Invalid(format!(
                "duplicate or retired entity {id}. Choose a new ID"
            )));
        }
        affected.insert(id.clone());
        if let Some(e) = c.entities.get(id) {
            related(e, &mut affected)
        }
        if let Change::Create { entity } | Change::Replace { entity } = ch {
            related(entity, &mut affected)
        }
    }
    Ok(Applied {
        population: None,
        schema: SCHEMA,
        sequence,
        year: s.event.year,
        priority: s.event.priority,
        id: s.event.id.clone(),
        source: s.source.clone(),
        kind: s.kind(),
        description: s.event.description.clone(),
        definition: digest(s),
        summary,
        affected,
        changes,
    })
}
