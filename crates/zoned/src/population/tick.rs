use super::*;
use allocation::{assign, residential};

fn weighted(weights: &[u16], n: u64) -> usize {
    let mut k = n % weights.iter().map(|&v| u64::from(v)).sum::<u64>();
    for (i, &w) in weights.iter().enumerate() {
        if k < u64::from(w) {
            return i;
        }
        k -= u64::from(w)
    }
    unreachable!("validated weights")
}
fn join(p: &mut State, id: &Id, h: &Id) -> Result<()> {
    let y = p.frame.year;
    let group = p.households.entry(h.clone()).or_insert_with(|| {
        p.frame.flow.formed += 1;
        Household {
            formed: y,
            dissolved: None,
            members: BTreeSet::new(),
            supported: false,
            home: None,
            since: None,
            housing_reason: String::new(),
            grocery: Choice::default(),
        }
    });
    if group.dissolved.is_some() {
        return Err(Invalid(format!("{y} household {h} already dissolved")));
    }
    group.members.insert(id.clone());
    let x = p
        .citizens
        .get_mut(id)
        .ok_or_else(|| Invalid(format!("{y} unknown citizen {id}")))?;
    if let Some(old) = x.household.replace(h.clone())
        && old != *h
    {
        p.households
            .get_mut(&old)
            .expect("existing household")
            .members
            .remove(id);
    }
    Ok(())
}
fn add(p: &mut State, b: Person, source: &str) -> Result<()> {
    if p.citizens.contains_key(&b.id) {
        return Err(Invalid(format!("duplicate citizen {}", b.id)));
    }
    p.citizens.insert(
        b.id.clone(),
        Citizen {
            name: b.name,
            born: b.born,
            arrived: b.arrived,
            ended: None,
            source: source.into(),
            status: Status::Resident,
            household: None,
            preferences: b.preferences,
            labor: Labor::Outside,
            job: Choice::default(),
            coffee: Choice::default(),
        },
    );
    join(p, &b.id, &b.household)
}
fn generate(p: &mut State, c: &City, s: &Spec, n: u32, births: Vec<Id>) -> Result<()> {
    let a = &s.assumptions;
    let y = p.frame.year;
    let mut left = 0;
    let mut group = Id(String::new());
    for (id, birth) in (0..n)
        .map(|i| (Id(format!("citizen:{y}:{i}")), None))
        .chain(
            births
                .into_iter()
                .map(|h| (Id(format!("birth:{y}:{h}")), Some(h))),
        )
    {
        let rand = |key: &str| draw(p.frame.seed, &c.city.id, &id, y, key);
        let born = birth.is_some();
        if let Some(h) = birth {
            group = h
        } else {
            if left == 0 {
                group = Id(format!("house:{id}"));
                left = 1 + weighted(&a.size_weights, rand("size"))
            }
            left -= 1;
        }
        let age = if born {
            0
        } else {
            let (min, width) =
                [(0, 18), (18, 47), (65, 21)][weighted(&a.age_weights, rand("band"))];
            min + rand("age") % width
        };
        let name = format!(
            "{} {}",
            a.given[(rand("given") % a.given.len() as u64) as usize],
            a.family[(rand("family") % a.family.len() as u64) as usize]
        );
        let preferences = Preferences {
            participates: rand("labor") % 1000 < u64::from(a.participation),
            minutes: (5 + rand("minutes") % 36) as u16,
            strict: rand("strict") % 1000 < u64::from(a.strict),
            income_weight: (rand("pay") % 5) as u16,
            stability_seconds: (rand("stay") % 301) as u16,
        };
        add(
            p,
            Person {
                id,
                name,
                arrived: y,
                born: Year::try_from((i32::from(y.number()) - age as i32).max(1))
                    .map_err(|e| Invalid(e.to_string()))?,
                household: group.clone(),
                preferences,
                died: None,
                departed: None,
            },
            if born {
                "birth"
            } else if y == s.reference_year {
                "initial"
            } else {
                "immigration"
            },
        )?;
    }
    Ok(())
}
fn demographics(p: &mut State, c: &City, s: &Spec) -> Result<()> {
    let a = &s.assumptions;
    let y = p.frame.year;
    let seed = p.frame.seed;
    let hit = |id: &Id, key: &str, rate: u16| {
        rate > 0 && draw(seed, &c.city.id, id, y, key) % 1000 < u64::from(rate)
    };
    let initial = y == s.reference_year;
    let mut n = if initial {
        s.initial_residents
    } else {
        s.cohorts.get(&y.to_string()).copied().unwrap_or(0)
    };
    let authored: BTreeMap<_, _> = s.people.iter().map(|x| (&x.id, x)).collect();
    for (id, x) in &mut p.citizens {
        if x.status != Status::Resident {
            continue;
        }
        p.frame.flow.opening += 1;
        if hit(id, "immigration", a.immigration) {
            n += 1
        }
        let (death, leave) = if let Some(b) = authored.get(id) {
            (b.died == Some(y), b.departed == Some(y))
        } else {
            (
                hit(
                    id,
                    "death",
                    if x.age(y) >= 65 {
                        a.senior_death
                    } else {
                        a.death
                    },
                ),
                hit(id, "departure", a.emigration),
            )
        };
        if death || leave {
            x.status = if death {
                p.frame.flow.deaths += 1;
                Status::Deceased
            } else {
                p.frame.flow.emigration += 1;
                Status::Former
            };
            x.ended = Some(y);
            x.labor = Labor::Outside;
            x.job = Choice::default();
            x.coffee = Choice::default();
            let h = x.household.take().expect("resident");
            p.households
                .get_mut(&h)
                .expect("existing household")
                .members
                .remove(id);
        }
    }
    let births: Vec<_> = p
        .households
        .iter()
        .filter(|(id, h)| {
            h.members
                .iter()
                .any(|m| (18..=45).contains(&p.citizens[m].age(y)))
                && hit(id, "birth", a.birth)
        })
        .map(|(id, _)| id.clone())
        .collect();
    if p.citizens.len()
        + births.len()
        + n as usize
        + s.people.iter().filter(|b| b.arrived == y).count()
        > 250000
    {
        return Err(Invalid(format!("{y} exceeds 250000 historical citizens")));
    }
    p.frame.flow.births = births.len() as u32;
    if initial {
        p.frame.flow.initial = n
    } else {
        p.frame.flow.immigration = n
    }
    generate(p, c, s, n, births)?;
    for b in s.people.iter().filter(|b| b.arrived == y) {
        if initial {
            p.frame.flow.initial += 1
        } else if b.born == y {
            p.frame.flow.births += 1
        } else {
            p.frame.flow.immigration += 1
        }
        add(p, b.clone(), "authored")?
    }
    for o in s.orders.iter().filter(|o| o.year == y) {
        if !p
            .citizens
            .get(&o.citizen)
            .is_some_and(|x| x.status == Status::Resident)
        {
            return Err(Invalid(format!("{y} {} is not resident", o.citizen)));
        }
        if let Some(h) = &o.join {
            join(p, &o.citizen, h)?
        }
    }
    for h in p
        .households
        .values_mut()
        .filter(|h| h.members.is_empty() && h.dissolved.is_none())
    {
        h.dissolved = Some(y);
        h.home = None;
        h.since = None;
        h.grocery = Choice::default();
        h.housing_reason = "dissolved".into();
        h.supported = false;
        p.frame.flow.dissolved += 1;
    }
    Ok(())
}
fn home(h: &Household) -> Option<Id> {
    h.home.as_ref().map(|u| u.building.clone())
}
fn changes(p: &mut State, old: Option<&State>, records: &[simulation::Applied]) -> Vec<Event> {
    let mut events = vec![];
    let y = p.frame.year;
    let mut emit =
        |subject: &Id, kind: &str, before: Option<Id>, after: Option<Id>, reason: &str| {
            let cause = records
                .iter()
                .filter(|e| {
                    before
                        .iter()
                        .chain(&after)
                        .any(|id| e.changes.contains_key(id) && e.kind != "entity.rename")
                        || matches!(
                            e.kind.as_str(),
                            "street.construct"
                                | "street.remove"
                                | "street.modify"
                                | "district.establish"
                        ) && matches!(
                            kind,
                            "coffee"
                                | "employment"
                                | "grocery"
                                | "purchase"
                                | "grocery_route"
                                | "commute_route"
                                | "coffee_route"
                        )
                })
                .map(|e| e.id.clone())
                .collect();
            events.push(Event {
                id: Id(format!("life:{y}:{kind}:{subject}")),
                year: y,
                subject: subject.clone(),
                kind: kind.into(),
                before,
                after,
                cause,
                reason: reason.into(),
            });
        };
    for (id, x) in &p.citizens {
        let prev = old.and_then(|s| s.citizens.get(id));
        if prev == Some(x) {
            continue;
        }
        let prior = prev.and_then(|x| x.household.clone());
        if prev.is_none() {
            emit(
                id,
                if x.source == "birth"
                    || x.source == "authored" && x.born == y && p.frame.flow.initial == 0
                {
                    "born"
                } else {
                    "arrived"
                },
                None,
                x.household.clone(),
                &x.source,
            )
        } else if x.status != Status::Resident {
            emit(
                id,
                if x.status == Status::Former {
                    "departed"
                } else {
                    "died"
                },
                prior,
                None,
                if x.source == "authored" {
                    "authored"
                } else if x.status == Status::Former {
                    "emigration_draw"
                } else {
                    "mortality_draw"
                },
            )
        } else if prior != x.household {
            emit(id, "membership", prior, x.household.clone(), "authored")
        }
        if x.labor == Labor::Retired && prev.is_none_or(|x| x.labor != Labor::Retired) {
            emit(id, "retired", None, None, "retirement_age")
        }
        for (kind, last, now) in [
            ("employment", prev.map(|v| &v.job), &x.job),
            ("coffee", prev.map(|v| &v.coffee), &x.coffee),
        ] {
            let before = last.and_then(|v| v.destination.clone());
            if before != now.destination || last.is_some_and(|v| v.seconds != now.seconds) {
                if kind == "employment"
                    && before.is_some()
                    && before != now.destination
                    && matches!(x.labor, Labor::Seeking | Labor::Employed)
                {
                    p.frame.flow.jobs_lost += 1
                }
                emit(
                    id,
                    if before == now.destination {
                        if kind == "employment" {
                            "commute_route"
                        } else {
                            "coffee_route"
                        }
                    } else {
                        kind
                    },
                    before,
                    now.destination.clone(),
                    if x.status != Status::Resident {
                        "inactive"
                    } else if x.labor == Labor::Retired && kind == "employment" {
                        "retirement_age"
                    } else {
                        &now.reason
                    },
                );
            }
        }
    }
    for (id, h) in &p.households {
        let prev = old.and_then(|s| s.households.get(id));
        if prev == Some(h) {
            continue;
        }
        let before = prev.and_then(home);
        let after = home(h);
        if prev.is_none() {
            emit(id, "formed", None, None, "first_member")
        }
        if h.dissolved.is_some() {
            emit(id, "dissolved", before, None, "last_member");
            continue;
        }
        if prev.is_none() || prev.and_then(|v| v.home.as_ref()) != h.home.as_ref() {
            let displaced = before.as_ref().is_some_and(|b| {
                p.frame
                    .housing
                    .get(b)
                    .is_none_or(|v| usize::from(v.capacity) < h.members.len())
            });
            if displaced {
                p.frame.flow.displaced += 1;
                if after.is_some() {
                    p.frame.flow.relocated += 1
                }
            }
            emit(
                id,
                if displaced { "displaced" } else { "residence" },
                before,
                after,
                &h.housing_reason,
            )
        }
        let last = prev.map(|v| &v.grocery);
        let before = last.and_then(|v| v.destination.clone());
        if before != h.grocery.destination
            || last.is_none_or(|v| v.seconds != h.grocery.seconds || v.reason != h.grocery.reason)
        {
            if before.is_some() && before != h.grocery.destination {
                p.frame.flow.grocery_lost += 1
            }
            emit(
                id,
                if before == h.grocery.destination {
                    "grocery_route"
                } else {
                    "grocery"
                },
                before,
                h.grocery.destination.clone(),
                &h.grocery.reason,
            )
        }
    }
    if let Some(a) = &p.commerce {
        for (id, b) in &a.households {
            let prior = old.and_then(|p| p.commerce.as_ref()?.households.get(id));
            if prior.is_none_or(|v| {
                v.store != b.store || v.spend_cents != b.spend_cents || v.reason != b.reason
            }) {
                emit(
                    id,
                    "purchase",
                    prior.and_then(|v| v.store.clone()),
                    b.store.clone(),
                    &b.reason,
                );
            }
        }
    }
    // Preserve the link to the specific residence change when a provider
    // remains open but a household loses its origin or changes its route.
    let moves: BTreeMap<_, _> = events
        .iter()
        .filter(|e| matches!(e.kind.as_str(), "displaced" | "residence"))
        .map(|e| (e.subject.clone(), e.id.clone()))
        .collect();
    for e in &mut events {
        let group = match e.kind.as_str() {
            "purchase" | "grocery" | "grocery_route" => Some(&e.subject),
            "employment" | "coffee" | "coffee_route" | "commute_route" => {
                p.citizens[&e.subject].household.as_ref()
            }
            _ => None,
        };
        if let Some(link) = group.and_then(|h| moves.get(h)) {
            e.cause.push(link.clone());
        }
    }
    events
}
/// Resolve one annual transaction without mutating the input city.
pub fn advance(c: &City, s: &Spec, y: Year, records: &[simulation::Applied]) -> Result<Delta> {
    let old = c.population.as_ref();
    if old.map_or(s.reference_year != y, |p| {
        p.frame.year.number() + 1 != y.number()
    }) {
        return Err(Invalid(format!("nonconsecutive Life tick {y}")));
    }
    let mut housing = BTreeMap::new();
    let mut jobs = BTreeMap::new();
    for (id, e) in &c.entities {
        if residential(e) {
            housing.insert(
                id.clone(),
                *s.homes.get(id).unwrap_or(&s.assumptions.default_home),
            );
        }
        if matches!(e, Entity::Business(_))
            && let Some(j) = s.jobs.get(id)
        {
            jobs.insert(id.clone(), *j);
        }
    }
    let frame = Frame {
        model: MODEL,
        retirement: s.assumptions.retirement,
        year: y,
        seed: s.seed.unwrap_or(c.city.seed),
        walking_minutes: s.assumptions.walking_minutes,
        flow: Flow::default(),
        housing,
        jobs,
        policies: s.policies.clone(),
    };
    let mut p = State {
        commerce: None,
        frame,
        citizens: old.map(|p| p.citizens.clone()).unwrap_or_default(),
        households: old.map(|p| p.households.clone()).unwrap_or_default(),
    };
    demographics(&mut p, c, s)?;
    assign(c, &mut p, s)?;
    let events = changes(&mut p, old, records);
    verify_state(c, &p, false)?;
    if let Some(old) = old {
        if let (Some(a), Some(before)) = (&mut p.commerce, &old.commerce) {
            a.sparsify(before);
        }
        p.citizens.retain(|id, x| old.citizens.get(id) != Some(x));
        p.households
            .retain(|id, x| old.households.get(id) != Some(x))
    }
    Ok(Delta { updates: p, events })
}
