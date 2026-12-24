//! Independent same-year experiments using ordinary source configuration and event files.
use std::{fs, path::Path};
use zoned::{
    simulation::{self, Simulation},
    *,
};
fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let root = Path::new("examples/placeville-life");
    let tmp = Path::new("dist/scenarios");
    fs::create_dir_all(tmp)?;
    let source = fs::read_to_string(root.join("Zoned.toml"))?;
    let end = "2026".parse()?;
    let run = |name: &str| -> std::result::Result<Simulation, Box<dyn std::error::Error>> {
        let mut text = source.clone();
        if name == "housing" {
            text.push_str("\n\"bank:block:0:0:lot:0:0:home\" = {units=16, capacity=10}\n");
        }
        let config = parse(&text)?;
        let mut events = simulation::load_schedule(root, &config)?;
        if name != "baseline" {
            let f = format!("scenarios/{name}.toml");
            events.extend(simulation::parse_events(
                &f,
                &fs::read_to_string(root.join(&f))?,
            )?);
        }
        let mut sim = Simulation::new(config, events)?;
        sim.advance_to(end)?;
        population::verify(sim.city())?;
        fs::write(tmp.join(format!("{name}.json")), snapshot(sim.city()))?;
        Ok(sim)
    };
    let base = run("baseline")?;
    for name in ["market", "demolition", "housing", "railway"] {
        let test = run(name)?;
        let r = population::impact(
            base.city().population.as_ref(),
            test.city().population.as_ref(),
        );
        println!(
            "{name}\n{}\n{} destinations lost · {} replaced · {} accommodated · {} commute changes",
            r.summary(),
            r.lost_grocery.len(),
            r.replaced_grocery.len(),
            r.accommodated.len(),
            r.changed_commute.len()
        );
        fs::write(tmp.join(format!("{name}-impact.json")), json(&r))?;
        match name {
            "market" => assert!(
                !r.lost_jobs.is_empty()
                    && !r.replaced_grocery.is_empty()
                    && !r.newly_unmet.is_empty()
            ),
            "demolition" => assert_eq!(r.displaced.len(), 1),
            "housing" => assert!(!r.accommodated.is_empty()),
            _ => assert!(!r.changed_commute.is_empty() && !r.changed_grocery.is_empty()),
        }
    }
    let life = population::history(base.timeline(), &Id("margaret-holloway".into()), end);
    for k in ["born", "employment", "retired", "displaced"] {
        assert!(life.iter().any(|e| e.kind == k))
    }
    println!("Margaret · {} events", life.len());
    let tiny = compile(parse(&fs::read_to_string(
        "examples/last-home/Zoned.toml",
    )?)?)?;
    let p = tiny.population.unwrap();
    assert_eq!(p.stats().unhoused, 1);
    for (id, h) in p.active() {
        println!("{id} · {}", h.housing_reason)
    }
    Ok(())
}
