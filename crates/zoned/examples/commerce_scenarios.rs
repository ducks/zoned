//! Recompute every intervention from the same unmodified chronology.
use std::{fs, path::Path};
use zoned::{simulation::*, *};
fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let root = Path::new("examples/placeville-commerce");
    let out = Path::new("dist/commerce-scenarios");
    fs::create_dir_all(out)?;
    let source = fs::read_to_string(root.join("Zoned.toml"))?;
    let run = |name: &str| -> std::result::Result<City, Box<dyn std::error::Error>> {
        let mut input: toml::Value = toml::from_str(&source)?;
        match name {
            "price" => input["commerce"]["grocers"]["grocer"]["basket_cents"] = 150000.into(),
            "wage" => input["population"]["jobs"]["grocer"]["annual_cents"] = 4000000.into(),
            _ => (),
        }
        let cfg = parse(&toml::to_string(&input)?)?;
        let mut events = load_schedule(root, &cfg)?;
        if matches!(name, "market" | "railway") {
            let file = format!("scenarios/{name}.toml");
            events.extend(parse_events(
                &file,
                &fs::read_to_string(root.join("../placeville-life").join(&file))?,
            )?);
        }
        let mut sim = Simulation::new(cfg, events)?;
        let end = "2026".parse()?;
        sim.advance_to(end)?;
        let city = sim.state_at(end)?;
        assert_eq!(snapshot(sim.city()), snapshot(&city));
        population::verify(&city)?;
        fs::write(out.join(format!("{name}.json")), snapshot(&city))?;
        Ok(city)
    };
    let base = run("baseline")?;
    for name in ["price", "wage", "market", "railway"] {
        let city = run(name)?;
        let impact = population::impact(base.population.as_ref(), city.population.as_ref());
        let changes = impact.commerce.as_ref().unwrap();
        let report = changes.after.as_ref().unwrap();
        println!(
            "{name} · {} buying · {} unaffordable · {} without access · {} sales · {} job losses · {} wage changes · {} gained · {} lost",
            report.buying,
            report.unaffordable,
            report.no_access,
            report.sales,
            impact.lost_jobs.len(),
            changes.changed_wages.len(),
            changes.gained_purchase.len(),
            changes.lost_purchase.len()
        );
        fs::write(out.join(format!("{name}-impact.json")), json(&impact))?;
    }
    Ok(())
}
