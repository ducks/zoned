use super::*;
pub(super) fn residential(e: &Entity) -> bool {
    matches!(e,Entity::Building{profile,..} if profile.as_ref().is_none_or(|p|p.usage==Use::Residential))
}
pub(super) struct Routes<'a> {
    city: &'a City,
    trees: BTreeMap<Id, BTreeMap<Node, i64>>,
}
impl<'a> Routes<'a> {
    pub fn new(city: &'a City) -> Self {
        let mut trees = BTreeMap::new();
        for (id, e) in &city.entities {
            if let Entity::Business(b) = e
                && let Some(Entity::Street(s)) = city.entities.get(&b.street)
            {
                trees.insert(
                    id.clone(),
                    network::distances(&city.edges, [Node(b.at, s.level)]),
                );
            }
        }
        Self { city, trees }
    }
    pub fn time(&self, home: &Unit, dest: &Id) -> Option<i64> {
        let Entity::Building { frontage, door, .. } = self.city.entities.get(&home.building)?
        else {
            return None;
        };
        let mm = self.trees.get(dest)?.get(&Node(*frontage, 0))? + (door.1 - frontage.1).abs();
        Some((mm + self.city.walking_mm_s - 1) / self.city.walking_mm_s)
    }
    fn choose(&self, request: Request<'_>, options: &BTreeMap<Id, Jobs>) -> Choice {
        self.select(request, options, |_| true)
    }
    fn select(
        &self,
        request: Request<'_>,
        options: &BTreeMap<Id, Jobs>,
        mut accept: impl FnMut(&Id) -> bool,
    ) -> Choice {
        let Request {
            home,
            pref,
            previous,
            year,
            pin,
        } = request;
        let fail = |reason: &str| Choice {
            reason: reason.into(),
            ..Default::default()
        };
        let Some(home) = home else {
            return fail("no_origin");
        };
        let mut reason = "no_provider";
        let mut screened = Screening::default();
        let mut best = None;
        for (id, job) in options {
            if pin.is_some_and(|p| p != id) {
                continue;
            }
            if job.positions == 0 {
                screened.full += 1;
                if reason == "no_provider" {
                    reason = "full"
                }
                continue;
            }
            let Some(seconds) = self.time(home, id) else {
                screened.disconnected += 1;
                if reason != "mandatory_limit" {
                    reason = "unreachable"
                }
                continue;
            };
            let over = (seconds - i64::from(pref.minutes) * 60).max(0);
            if pref.strict && over > 0 {
                screened.over_limit += 1;
                reason = "mandatory_limit";
                continue;
            }
            screened.eligible += 1;
            if !accept(id) {
                continue;
            }
            let same = previous.destination.as_ref() == Some(id);
            let score = seconds + over
                - i64::from(job.annual_cents / 10000) * i64::from(pref.income_weight)
                - if same {
                    i64::from(pref.stability_seconds)
                } else {
                    0
                };
            let rank = (score, id, seconds, same, over);
            if best.is_none_or(|v| rank < v) {
                best = Some(rank)
            }
        }
        let Some((score, id, seconds, same, over)) = best else {
            return Choice {
                screened,
                ..fail(reason)
            };
        };
        Choice {
            screened,
            destination: Some(id.clone()),
            seconds: Some(seconds),
            since: if same { previous.since } else { Some(year) },
            score: Some(score),
            reason: if pin.is_some() {
                "authored"
            } else if over > 0 {
                "outside_preference"
            } else {
                "lowest_cost"
            }
            .into(),
        }
    }
}
struct Request<'a> {
    home: Option<&'a Unit>,
    pref: &'a Preferences,
    previous: &'a Choice,
    year: Year,
    pin: Option<&'a Id>,
}

pub(super) fn assign(c: &City, p: &mut State, s: &Spec) -> Result<()> {
    let y = p.frame.year;
    let mut vacant: BTreeMap<u16, BTreeSet<Unit>> = BTreeMap::new();
    if p.frame
        .housing
        .values()
        .map(|h| u64::from(h.units))
        .sum::<u64>()
        > 500000
    {
        return Err(Invalid("Life supports up to 500000 units".into()));
    }
    for (id, h) in &p.frame.housing {
        for slot in 1..=h.units {
            vacant.entry(h.capacity).or_default().insert(Unit {
                building: id.clone(),
                slot,
            });
        }
    }
    let mut homes = BTreeMap::new();
    let mut pins = BTreeMap::new();
    for order in s.orders.iter().filter(|o| o.year == y) {
        let Some(h) = p
            .citizens
            .get(&order.citizen)
            .and_then(|x| x.household.as_ref())
        else {
            return Err(Invalid(format!("{y} inactive citizen {}", order.citizen)));
        };
        if let Some(id) = &order.home
            && homes.insert(h.clone(), id).is_some()
        {
            return Err(Invalid(format!("{y} conflicting homes for {h}")));
        }
        if let Some(id) = &order.workplace {
            pins.insert(order.citizen.clone(), id);
        }
    }
    let mut waiting = vec![];
    for (id, h) in &mut p.households {
        if h.dissolved.is_some() {
            continue;
        }
        h.supported = h.members.iter().all(|m| p.citizens[m].age(y) < 18);
        if let Some(u) = &h.home
            && homes.get(id).is_none_or(|b| **b == u.building)
            && let Some(spec) = p.frame.housing.get(&u.building)
            && usize::from(spec.capacity) >= h.members.len()
            && vacant.get_mut(&spec.capacity).is_some_and(|v| v.remove(u))
        {
            continue;
        }
        waiting.push((
            !homes.contains_key(id),
            h.home.is_none(),
            draw(p.frame.seed, &c.city.id, id, y, "housing"),
            id.clone(),
        ));
    }
    waiting.sort();
    for (_, _, _, id) in waiting {
        let h = p.households.get_mut(&id).expect("queued household");
        let pin = homes.get(&id);
        h.home = vacant
            .iter_mut()
            .filter(|(size, _)| usize::from(**size) >= h.members.len())
            .find_map(|(_, units)| {
                if let Some(b) = pin {
                    let key = units
                        .range(
                            Unit {
                                building: (*b).clone(),
                                slot: 1,
                            }..,
                        )
                        .next()?
                        .clone();
                    if key.building != **b {
                        return None;
                    }
                    units.take(&key)
                } else {
                    units.pop_first()
                }
            });
        if pin.is_some() && h.home.is_none() {
            return Err(Invalid(format!(
                "{y} unavailable or undersized authored home for {id}"
            )));
        }
        h.since = h.home.as_ref().map(|_| y);
        h.housing_reason = if pin.is_some() {
            "authored"
        } else if h.home.is_some() {
            "smallest_fit"
        } else {
            "no_suitable_vacancy"
        }
        .into();
    }
    let r = Routes::new(c);
    let services = |kind: &str| {
        c.entities
            .iter()
            .filter_map(|(id, e)| match e {
                Entity::Business(b) if b.services.iter().any(|s| s.0 == kind) => Some((
                    id.clone(),
                    Jobs {
                        positions: 1,
                        annual_cents: 0,
                    },
                )),
                _ => None,
            })
            .collect::<BTreeMap<_, _>>()
    };
    let grocery = services("grocery");
    let coffee = services("coffee");
    for h in p.households.values_mut().filter(|h| h.dissolved.is_none()) {
        let pref = shopping_preferences(h.members.iter().map(|m| &p.citizens[m]));
        h.grocery = r.choose(
            Request {
                home: h.home.as_ref(),
                pref: &pref,
                previous: &h.grocery,
                year: y,
                pin: None,
            },
            &grocery,
        );
    }
    let mut jobs = p.frame.jobs.clone();
    let mut queue = vec![];
    for (id, x) in &mut p.citizens {
        let Some(h) = &x.household else { continue };
        let home = p.households[h].home.as_ref();
        x.coffee = r.choose(
            Request {
                home,
                pref: &x.preferences,
                previous: &x.coffee,
                year: y,
                pin: None,
            },
            &coffee,
        );
        x.labor = if x.age(y) >= s.assumptions.retirement {
            Labor::Retired
        } else if x.age(y) < 18 || !x.preferences.participates {
            Labor::Outside
        } else {
            Labor::Seeking
        };
        if x.labor != Labor::Seeking {
            if pins.contains_key(id) {
                return Err(Invalid(format!("{y} {id} ineligible for authored job")));
            }
            x.job = Choice::default();
            continue;
        }
        let pin = pins.get(id).copied();
        if let Some(old) = &x.job.destination
            && pin.is_none_or(|b| b == old)
        {
            let kept = r.choose(
                Request {
                    home,
                    pref: &x.preferences,
                    previous: &x.job,
                    year: y,
                    pin: Some(old),
                },
                &jobs,
            );
            if kept.destination.is_some() {
                jobs.get_mut(old).expect("eligible job").positions -= 1;
                x.job = Choice {
                    reason: if kept
                        .seconds
                        .is_some_and(|t| t > i64::from(x.preferences.minutes) * 60)
                    {
                        "outside_preference"
                    } else {
                        "retained"
                    }
                    .into(),
                    ..kept
                };
                x.labor = Labor::Employed;
                continue;
            }
        }
        queue.push((
            pin.is_none(),
            draw(p.frame.seed, &c.city.id, id, y, "employment"),
            id.clone(),
        ));
    }
    queue.sort();
    for (_, _, id) in queue {
        let x = p.citizens.get_mut(&id).expect("queued worker");
        let pin = pins.get(&id).copied();
        let h = &p.households[x.household.as_ref().expect("active")];
        x.job = r.choose(
            Request {
                home: h.home.as_ref(),
                pref: &x.preferences,
                previous: &x.job,
                year: y,
                pin,
            },
            &jobs,
        );
        if let Some(j) = &x.job.destination {
            jobs.get_mut(j).expect("eligible job").positions -= 1;
            x.labor = Labor::Employed
        } else if pin.is_some() {
            return Err(Invalid(format!(
                "{y} authored job for {id} unavailable · {}",
                x.job.reason
            )));
        }
    }
    if let Some(terms) = &s.commerce {
        p.commerce = Some(commerce::settle(c, p, terms, &grocery, |id, h, accept| {
            let pref = shopping_preferences(h.members.iter().map(|m| &p.citizens[m]));
            let empty = Choice::default();
            let previous = c
                .population
                .as_ref()
                .and_then(|old| old.households.get(id))
                .map_or(&empty, |v| &v.grocery);
            r.select(
                Request {
                    home: h.home.as_ref(),
                    pref: &pref,
                    previous,
                    year: y,
                    pin: None,
                },
                &grocery,
                accept,
            )
        })?);
    }
    Ok(())
}
pub fn shopping_preferences<'a>(members: impl Iterator<Item = &'a Citizen>) -> Preferences {
    let mut pref = Preferences {
        minutes: u16::MAX,
        ..Default::default()
    };
    for x in members {
        pref.minutes = pref.minutes.min(x.preferences.minutes);
        pref.strict |= x.preferences.strict;
    }
    pref
}
