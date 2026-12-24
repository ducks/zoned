use proptest::prelude::*;
use zoned::{
    population::*,
    simulation::{Simulation, Year, parse_events},
    *,
};
const LAST: &str = include_str!("../../../examples/last-home/Zoned.toml");
const BAY: &str = include_str!("../../../examples/connected/Zoned.toml");
const CLOCK: &str = "\n[simulation]\nstart_year=1999\nend_year=2005\nsnapshot_interval=2\n";
fn id(s: &str) -> Id {
    Id(s.into())
}
fn y(n: i32) -> Year {
    n.try_into().unwrap()
}
fn source(n: u32) -> String {
    format!(
        "{BAY}{CLOCK}
[population]
reference_year=2000
initial_residents={n}
[population.jobs.market]
positions=3
[population.assumptions]
given=['Kit']
family=['Vale']
age_weights=[0,1,0]
participation=1000
size_weights=[1]
strict=0
"
    )
}
fn sim(source: &str, events: &str) -> Simulation {
    Simulation::new(
        parse(source).unwrap(),
        if events.is_empty() {
            vec![]
        } else {
            parse_events("fixture", events).unwrap()
        },
    )
    .unwrap()
}
fn state(s: &Simulation) -> &State {
    s.city().population.as_ref().unwrap()
}
#[test]
fn draws_and_last_unit() {
    for (key, want) in [("one", 5305079839347379889), ("two", 10579976163738645131)] {
        assert_eq!(
            draw(7, &id("landing"), &id(key), y(2000), "employment"),
            want
        )
    }
    let (head, people) = LAST.split_once("[[population.people]]").unwrap();
    let (one, two) = people.split_once("[[population.people]]").unwrap();
    let alt = format!("{head}[[population.people]]{two}\n[[population.people]]{one}");
    let c = compile(parse(LAST).unwrap()).unwrap();
    assert_eq!(
        snapshot(&c),
        snapshot(&compile(parse(&alt).unwrap()).unwrap())
    );
    let p = c.population.as_ref().unwrap();
    assert!(p.households[&id("blue")].home.is_some());
    assert_eq!(
        p.households[&id("red")].housing_reason,
        "no_suitable_vacancy"
    );
    let stats = p.stats();
    assert_eq!((stats.unhoused, stats.employed, stats.seeking), (1, 0, 2));
    assert!(stats.findings[0].blocks);
    assert!(p.citizens.values().all(|x| x.name == "Ash Vale"));
    let invalid = LAST.replace("id = \"one\"", "id = \"two\"");
    assert!(parse(&invalid).is_err());
}
#[test]
fn reject_invalid_inputs() {
    for (old, new) in [
        ("size_weights=[1]", "size_weights=[]"),
        ("strict=0", "strict=1001"),
        ("reference_year=2000", "reference_year=1998"),
        ("age_weights=[0,1,0]", "age_weights=[0,0,0]"),
        ("participation=1000", "mobility='car'"),
    ] {
        assert!(parse(&source(1).replace(old, new)).is_err())
    }
    for invalid in ["citizen:2000:0", "two", "blue"] {
        assert!(parse(&LAST.replace("id = \"one\"", &format!("id = \"{invalid}\""))).is_err())
    }
}
#[test]
fn capacity_routes_week_and_closure() {
    let mut s = sim(
        &source(12),
        "[[events]]\nyear=2001\nid='close'\n[events.action]\ntype='business.close'\nbusiness='market'",
    );
    s.advance_to(y(1999)).unwrap();
    assert!(s.city().population.is_none());
    s.advance_one_year().unwrap();
    let p = state(&s);
    let stats = p.stats();
    assert_eq!((stats.employed, stats.seeking, stats.reachable), (3, 9, 12));
    let mut times: Vec<_> = p
        .active()
        .map(|(_, h)| h.grocery.seconds.unwrap())
        .collect();
    times.sort();
    assert_eq!(stats.median_seconds, Some(times[5]));
    assert_eq!(stats.p95_seconds, Some(times[11]));
    let (key, _) = p
        .residents()
        .find(|(_, x)| x.labor == Labor::Employed)
        .unwrap();
    let week = p.week(key).unwrap();
    assert_eq!(week.iter().filter(|a| a.kind == "walk").count(), 12);
    for pair in week.windows(2) {
        if pair[0].day == pair[1].day {
            assert_eq!(pair[0].end_seconds, pair[1].start_seconds)
        }
    }
    let before = p.clone();
    s.advance_one_year().unwrap();
    let after = state(&s);
    let effect = impact(Some(&before), Some(after));
    assert_eq!(effect.lost_jobs.len(), 3);
    assert_eq!(effect.newly_unmet.len(), 12);
    assert!(
        after
            .active()
            .all(|(_, h)| h.grocery.reason == "no_provider")
    );
    assert!(
        s.timeline()
            .last()
            .unwrap()
            .population
            .as_ref()
            .unwrap()
            .events
            .iter()
            .any(|e| e.cause.contains(&id("close")))
    );
}
#[test]
fn empty_denominators_and_invariants() {
    let mut s = sim(
        &format!(
            "{}\n[[population.policies]]\nid='food-access'\nkind='grocery_coverage'\nthreshold=8000",
            source(0)
        ),
        "",
    );
    s.advance_to(y(2001)).unwrap();
    let t = state(&s).stats();
    assert_eq!(t.coverage_bp, None);
    assert_eq!(t.unemployment_bp, None);
    assert_eq!(t.findings[0].status, "not_applicable");
    let mut s = sim(&source(3), "");
    s.advance_to(y(2000)).unwrap();
    for fault in 0..5 {
        let mut c = s.city().clone();
        let p = c.population.as_mut().unwrap();
        let home = p.active().next().unwrap().1.home.clone();
        match fault {
            0 => p.frame.flow.opening += 1,
            1 => p.households.values_mut().nth(1).unwrap().home = home,
            2 => p.citizens.values_mut().next().unwrap().job.seconds = Some(999999),
            3 => p.frame.model += 1,
            _ => p.frame.jobs.clear(),
        }
        assert!(verify(&c).is_err())
    }
}
#[test]
fn split_merge_dependents_retirement_and_release() {
    let src = format!(
        "{LAST}{CLOCK}
[[population.people]]
id='child'
name='Lee'
born=2000
arrived=2000
household='blue'
[[population.orders]]
citizen='two'
year=2001
join='red'
[[population.orders]]
citizen='two'
year=2002
join='new'
"
    )
    .replace("born = 1970", "born = 1937")
    .replace("household = \"red\"", "household = \"red\"\ndeparted=2002")
    .replace("household = \"blue\"", "household = \"blue\"\ndied=2003");
    let mut s = sim(&src, "");
    s.advance_to(y(2001)).unwrap();
    assert!(state(&s).households[&id("blue")].supported);
    s.advance_one_year().unwrap();
    let p = state(&s);
    assert_eq!(p.citizens[&id("two")].labor, Labor::Retired);
    assert_eq!(p.citizens[&id("one")].status, Status::Former);
    assert_eq!(p.stats().flow.dissolved, 1);
    s.advance_one_year().unwrap();
    let p = state(&s);
    assert_eq!(p.citizens[&id("two")].status, Status::Deceased);
    assert_eq!(p.stats().residents, 1);
    assert_eq!(p.stats().flow.deaths, 1);
}
#[test]
fn failed_assignment_rolls_back() {
    for invalid in ["home='missing'", "workplace='missing'"] {
        let mut s = sim(
            &format!("{LAST}{CLOCK}\n[[population.orders]]\nyear=2001\ncitizen='two'\n{invalid}"),
            "",
        );
        s.advance_to(y(2000)).unwrap();
        let before = snapshot(s.city());
        let count = s.timeline().len();
        assert!(s.advance_one_year().is_err());
        assert_eq!(s.current(), Some(y(2000)));
        assert_eq!(count, s.timeline().len());
        assert_eq!(before, snapshot(s.city()));
    }
}
#[test]
fn annual_rates_and_multifamily() {
    let mut s = sim(
        &format!(
            "{}\nimmigration=1000\nemigration=1000\ndefault_home={{units=3,capacity=3}}",
            source(5)
        ),
        "",
    );
    s.advance_to(y(2001)).unwrap();
    let p = state(&s);
    let f = &p.frame.flow;
    assert_eq!(
        (f.opening, f.immigration, f.emigration, p.stats().residents),
        (5, 5, 5, 5)
    );
    assert_eq!(
        p.active()
            .map(|(_, h)| &h.home.as_ref().unwrap().building)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        2
    );
    let mut s = sim(&format!("{}\nbirth=1000", source(20)), "");
    s.advance_to(y(2001)).unwrap();
    assert!(state(&s).frame.flow.births > 0);
    let mut s = sim(&format!("{}\ndeath=1000\nsenior_death=1000", source(8)), "");
    s.advance_to(y(2001)).unwrap();
    assert_eq!(state(&s).stats().residents, 0);
}
#[test]
fn independent_candidate_streams() {
    let run = |src: String| {
        let mut s = sim(&src, "");
        s.advance_to(y(2000)).unwrap();
        state(&s).clone()
    };
    let a = run(source(10));
    let b = run(source(11));
    let c = run(source(10).replace("seed = 9", "seed = 99"));
    for (key, x) in &a.citizens {
        let z = &b.citizens[key];
        assert_eq!(
            (&x.preferences, x.born, &x.household),
            (&z.preferences, z.born, &z.household)
        )
    }
    assert!(
        a.citizens
            .iter()
            .any(|(key, x)| x.preferences != c.citizens[key].preferences)
    );
}
proptest! {
 #![proptest_config(ProptestConfig::with_cases(12))]
 #[test]
 fn conservation_replay(n in 0..32u32,rate in 0..300u16){
 let src=format!("{}\nimmigration={rate}\ndeath={rate}\nbirth={rate}\nemigration={rate}",source(n));
 let mut s=sim(&src,"");s.advance_to(y(2005)).unwrap();
 let mut count=0;
 for year in 2000..=2005{
 let c=s.state_at(y(year)).unwrap();verify(&c).unwrap();let p=c.population.unwrap();let f=&p.frame.flow;
 prop_assert_eq!(count,f.opening);
 count+=f.initial+f.births+f.immigration;count-=f.deaths+f.emigration;
 prop_assert_eq!(count,p.stats().residents);
 }
 let mut resumed=sim(&src,"");resumed.advance_to(y(2002)).unwrap();resumed.advance_to(y(2005)).unwrap();
 prop_assert_eq!(json(&s.timeline()),json(&resumed.timeline()));prop_assert_eq!(state(&s),state(&resumed));
 }
}

#[test]
fn reserve_names_and_validate_capacity_kind() {
    for duplicate in ["landing", "shelter", "court"] {
        assert!(
            parse(&LAST.replace(
                "household = \"red\"",
                &format!("household = \"{duplicate}\"")
            ))
            .is_err()
        );
    }
    let mut s = sim(&source(1).replace("jobs.market", "jobs.pier"), "");
    assert!(s.advance_to(y(2005)).is_err());
    assert_eq!(s.current(), Some(y(2004)));
}

#[test]
fn strict_preferences_and_scored_replacements() {
    let src = format!(
        "{BAY}{CLOCK}
[[businesses]]
id='backup'
name='Backup'
street='pier'
at=[140,0]
services=['grocery']
[population]
reference_year=2000
[population.jobs]
market={{positions=1,annual_cents=100000}}
backup={{positions=1}}
[[population.people]]
id='kit'
name='Kit'
household='lake'
born=1982
arrived=2000
preferences={{minutes=1,strict=false}}"
    );
    let mut s = sim(
        &src,
        "[[events]]\nyear=2001\nid='close'\n[events.action]\ntype='business.close'\nbusiness='market'",
    );
    s.advance_to(y(2000)).unwrap();
    let p = state(&s);
    let job = &p.citizens[&id("kit")].job;
    assert_eq!(job.destination, Some(id("market")));
    let t = job.seconds.unwrap();
    assert!(t > 60);
    assert_eq!(job.score, Some(2 * t - 60 - 10));
    assert_eq!(
        p.households[&id("lake")].grocery.destination,
        Some(id("backup"))
    );
    s.advance_one_year().unwrap();
    assert_eq!(
        state(&s).citizens[&id("kit")].job.destination,
        Some(id("backup"))
    );
    let mut strict = sim(&src.replace("strict=false", "strict=true"), "");
    strict.advance_to(y(2000)).unwrap();
    assert_eq!(
        state(&strict).citizens[&id("kit")].job.screened.over_limit,
        2
    );
    assert_eq!(
        state(&strict).households[&id("lake")].grocery.reason,
        "mandatory_limit"
    );
}
