//! End-to-end latency, including the costs of verification and journal creation.
use std::{hint::black_box, path::Path, time::Instant};
use zoned::{simulation::*, *};
fn timed<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let value = black_box(f());
    print!(" {name}={:.3}ms", t.elapsed().as_secs_f64() * 1000.);
    value
}
fn main() {
    let y = |n: i32| Year::try_from(n).unwrap();
    for n in [100, 1000, 10000] {
        let cfg=parse(&format!("{}\n[simulation]\nstart_year=2000\n[population]\nreference_year=2000\ninitial_residents={n}\n[population.jobs.market]\npositions={}\n[population.assumptions]\ndefault_home={{units=150,capacity=5}}\nbirth=25\ndeath=4\nsenior_death=40\nimmigration=6\nemigration=3",include_str!("../../../examples/connected/Zoned.toml"),n/3)).unwrap();
        let events=parse_events("benchmark","[[events]]\nyear=2012\nid='close'\n[events.action]\ntype='business.close'\nbusiness='market'").unwrap();
        let mut sim = Simulation::new(cfg, events).unwrap();
        print!("{n}");
        timed("generate+house+employ", || sim.advance_one_year().unwrap());
        timed("one", || sim.advance_one_year().unwrap());
        timed("ten", || sim.advance_to(y(2011)).unwrap());
        let p = sim.city().population.clone().unwrap();
        timed("stats", || p.stats());
        timed("inspect", || {
            population::history(sim.timeline(), &Id("citizen:2000:0".into()), y(2011))
        });
        timed("replay", || sim.state_at(y(2010)).unwrap());
        timed("closure+impact", || {
            sim.advance_one_year().unwrap();
            population::impact(Some(&p), sim.city().population.as_ref())
        });
        println!(
            " log={}B",
            serde_json::to_vec(sim.timeline()).unwrap().len()
        );
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/placeville-life");
    let cfg = parse(include_str!("../../../examples/placeville-life/Zoned.toml")).unwrap();
    let events = load_schedule(&root, &cfg).unwrap();
    let mut sim = Simulation::new(cfg, events).unwrap();
    print!("Placeville");
    timed("137years", || sim.advance_to(y(2026)).unwrap());
    timed("replay", || sim.state_at(y(2026)).unwrap());
    if root.join(".zoned/simulation/manifest.json").exists() {
        let h = timed("open", || Archive::open(&root).unwrap());
        timed("checkpoint", || h.state_at(y(1975)).unwrap());
    }
    println!();
}
