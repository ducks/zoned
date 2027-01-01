//! Query resolved relationships without running allocation again.
use super::*;
use crate::simulation::Applied;
#[derive(Serialize, Debug)]
pub struct Activity {
    pub day: u8,
    pub start_seconds: i64,
    pub end_seconds: i64,
    pub kind: &'static str,
    pub origin: Id,
    pub destination: Id,
}
impl State {
    /// Representative week. Day 1 is Monday, intervals are half open.
    pub fn week(&self, id: &Id) -> Result<Vec<Activity>> {
        let x = self
            .citizens
            .get(id)
            .ok_or_else(|| Invalid(format!("{id} absent in {}", self.frame.year)))?;
        let h = x
            .household
            .as_ref()
            .and_then(|h| self.households.get(h))
            .ok_or_else(|| Invalid(format!("{id} is no longer resident")))?;
        let home = &h
            .home
            .as_ref()
            .ok_or_else(|| Invalid(format!("{id} has no residential origin")))?
            .building;
        let mut out = vec![];
        for day in 1..=7 {
            let (kind, d, start, end) = match day {
                6 => ("grocery", &h.grocery, 36000, 38700),
                7 => ("coffee", &x.coffee, 36000, 37800),
                _ => ("work", &x.job, 32400, 61200),
            };
            let mut push = |kind, from: i64, to: i64, a: &Id, b: &Id| {
                if from < to {
                    out.push(Activity {
                        kind,
                        day,
                        start_seconds: from,
                        end_seconds: to,
                        origin: a.clone(),
                        destination: b.clone(),
                    })
                }
            };
            if let (Some(dest), Some(t)) = (&d.destination, d.seconds) {
                if start < t || end + t > 86400 {
                    return Err(Invalid(format!("walk to {dest} exceeds day window")));
                }
                push("home", 0, start - t, home, home);
                push("walk", start - t, start, home, dest);
                push(kind, start, end, dest, dest);
                push("walk", end, end + t, dest, home);
                push("home", end + t, 86400, home, home);
            } else {
                push("home", 0, 86400, home, home)
            }
        }
        Ok(out)
    }
}
/// Follow the household that the subject actually belonged to each year.
pub fn history<'a>(log: &'a [Applied], id: &Id, y: Year) -> Vec<&'a Event> {
    let mut group = None;
    let mut events = vec![];
    for d in log
        .iter()
        .take_while(|e| e.year <= y)
        .filter_map(|e| e.population.as_ref())
    {
        if let Some(x) = d.updates.citizens.get(id) {
            group = x.household.as_ref()
        }
        for e in &d.events {
            if &e.subject == id
                || group == Some(&e.subject)
                || e.before.as_ref() == Some(id)
                || e.after.as_ref() == Some(id)
            {
                events.push(e)
            }
        }
    }
    events
}
#[derive(Debug, Serialize)]
pub struct Impact {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commerce: Option<commerce::Impact>,
    pub before: Option<Stats>,
    pub after: Option<Stats>,
    pub lost_jobs: Vec<Id>,
    pub reemployed: Vec<Id>,
    pub hired: Vec<Id>,
    pub changed_commute: Vec<Id>,
    pub displaced: Vec<Id>,
    pub displaced_residents: Vec<Id>,
    pub rehoused: Vec<Id>,
    pub accommodated: Vec<Id>,
    pub changed_grocery: Vec<Id>,
    pub lost_grocery: Vec<Id>,
    pub replaced_grocery: Vec<Id>,
    pub newly_unmet: Vec<Id>,
    pub newly_outside: Vec<Id>,
}
/// Net consequences at two explicit endpoints. Ignore exits when measuring disruption.
pub fn impact(before: Option<&State>, after: Option<&State>) -> Impact {
    let mut out = Impact {
        commerce: commerce::impact(before, after),
        before: before.map(State::stats),
        after: after.map(State::stats),
        lost_jobs: vec![],
        reemployed: vec![],
        hired: vec![],
        changed_commute: vec![],
        displaced: vec![],
        displaced_residents: vec![],
        rehoused: vec![],
        accommodated: vec![],
        changed_grocery: vec![],
        lost_grocery: vec![],
        replaced_grocery: vec![],
        newly_unmet: vec![],
        newly_outside: vec![],
    };
    if let (Some(a), Some(b)) = (before, after) {
        for (id, x) in b.residents() {
            let Some(old) = a.citizens.get(id) else {
                continue;
            };
            if old.job.seconds != x.job.seconds {
                out.changed_commute.push(id.clone())
            }
            if old.job.destination != x.job.destination {
                if old.job.destination.is_some()
                    && matches!(x.labor, Labor::Seeking | Labor::Employed)
                {
                    out.lost_jobs.push(id.clone());
                    if x.job.destination.is_some() {
                        out.reemployed.push(id.clone())
                    }
                }
                if x.job.destination.is_some() {
                    out.hired.push(id.clone())
                }
            }
        }
        for (id, h) in b.active() {
            let Some(old) = a.households.get(id) else {
                continue;
            };
            if old.home != h.home {
                if let Some(u) = &old.home {
                    if b.frame.housing.get(&u.building).is_none_or(|v| {
                        v.units < u.slot || usize::from(v.capacity) < h.members.len()
                    }) {
                        out.displaced.push(id.clone());
                        out.displaced_residents
                            .extend(old.members.intersection(&h.members).cloned());
                        if h.home.is_some() {
                            out.rehoused.push(id.clone())
                        }
                    }
                } else if h.home.is_some() {
                    out.accommodated.push(id.clone())
                }
            }
            let (left, right) = (&old.grocery, &h.grocery);
            if left.seconds != right.seconds || left.destination != right.destination {
                out.changed_grocery.push(id.clone())
            }
            if left.destination.is_some() && left.destination != right.destination {
                out.lost_grocery.push(id.clone());
                if right.destination.is_some() {
                    out.replaced_grocery.push(id.clone())
                } else {
                    out.newly_unmet.push(id.clone())
                }
            }
            if left
                .seconds
                .is_some_and(|t| t <= i64::from(a.frame.walking_minutes) * 60)
                && right
                    .seconds
                    .is_none_or(|t| t > i64::from(b.frame.walking_minutes) * 60)
            {
                out.newly_outside.push(id.clone())
            }
        }
    }
    out
}
impl Impact {
    pub fn summary(&self) -> String {
        let line = |v: &Option<Stats>| {
            let Some(s) = v else {
                return "no census".into();
            };
            format!(
                "{} · {} residents · {} households · {} vacant · {} unhoused · {} employed · {} seeking · {} within grocery target · {} blocking policies",
                s.year,
                s.residents,
                s.households,
                s.vacant,
                s.unhoused,
                s.employed,
                s.seeking,
                s.within_target,
                s.findings.iter().filter(|f| f.blocks).count()
            )
        };
        let budget=self.commerce.as_ref().and_then(|v|v.after.as_ref().map(|a|format!("\n{} changed buyers · {} buying · {} unaffordable · {} without access · {} cents sales",v.changed_buyers.len(),a.buying,a.unaffordable,a.no_access,a.sales))).unwrap_or_default();
        format!(
            "{}\n{}\n{} jobs lost, {} replacements · {} displaced, {} rehoused · {} grocery changes, {} newly unmet{budget}",
            line(&self.before),
            line(&self.after),
            self.lost_jobs.len(),
            self.reemployed.len(),
            self.displaced.len(),
            self.rehoused.len(),
            self.changed_grocery.len(),
            self.newly_unmet.len()
        )
    }
}

/// Modeled intentions, with unknown locations counted separately from at-home time.
impl State {
    pub fn activity(&self, day: u8, seconds: u32) -> Result<BTreeMap<&'static str, u32>> {
        if !(1..=7).contains(&day) || seconds >= 86400 {
            return Err(Invalid("expected day 1..7 and seconds 0..86399".into()));
        }
        let mut counts = BTreeMap::new();
        for (id, _) in self.residents() {
            let kind = self
                .week(id)
                .ok()
                .and_then(|rows| {
                    rows.into_iter().find(|v| {
                        v.day == day
                            && (v.start_seconds..v.end_seconds).contains(&i64::from(seconds))
                    })
                })
                .map_or("unknown", |v| v.kind);
            *counts.entry(kind).or_default() += 1;
        }
        Ok(counts)
    }
    /// Join building occupants to employment at all establishments in that building.
    pub fn occupancy(&self, city: &City, id: &Id) -> Occupancy {
        let households: Vec<_> = self
            .active()
            .filter(|(_, h)| h.home.as_ref().is_some_and(|u| &u.building == id))
            .map(|(k, _)| k.clone())
            .collect();
        let residents = households
            .iter()
            .flat_map(|k| self.households[k].members.iter().cloned())
            .collect();
        let workplaces:BTreeMap<_,_>=self.frame.jobs.iter().filter(|(k,_)|{
 *k==id||matches!(city.entities.get(k),Some(Entity::Business(b)) if b.building.as_ref()==Some(id))
}).map(|(k,v)|(k.clone(),*v)).collect();
        let employees = self
            .residents()
            .filter(|(_, x)| {
                x.job
                    .destination
                    .as_ref()
                    .is_some_and(|d| workplaces.contains_key(d))
            })
            .map(|(k, _)| k.clone())
            .collect();
        Occupancy {
            year: self.frame.year,
            housing: self.frame.housing.get(id).copied(),
            households,
            residents,
            workplaces,
            employees,
        }
    }
}
#[derive(Serialize)]
pub struct Occupancy {
    pub year: Year,
    pub housing: Option<Housing>,
    pub households: Vec<Id>,
    pub residents: Vec<Id>,
    pub workplaces: BTreeMap<Id, Jobs>,
    pub employees: Vec<Id>,
}
