//! Paired Life and Commerce trials on the same street network.
use std::time::Instant;
use zoned::{simulation::*, *};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let n: usize = args[0].parse().unwrap();
    let providers: usize = args[1].parse().unwrap();
    let enabled = args[2] == "commerce";
    let pay: u32 = args.get(3).map_or(2400000, |s| s.parse().unwrap());
    let minutes: u16 = args.get(4).map_or(30, |s| s.parse().unwrap());
    let mut source = include_str!("../../../examples/connected/Zoned.toml").to_string();
    let mut quotes="\n[commerce]\noutside_income_per_resident_cents=0\nother_cost_per_resident_cents=500000\n[commerce.grocers]\nmarket={basket_cents=180000,unit_cost_cents=90000,fixed_cost_cents=300000}\n".to_string();
    for i in 1..providers {
        source.push_str(&format!("\n[[businesses]]\nid='shop-{i}'\nname='Shop'\nstreet='pier'\nat=[{},0]\nservices=['grocery']\n",-230+i as i32*10));
        quotes.push_str(&format!(
            "shop-{i}={{basket_cents=150000,unit_cost_cents=90000,fixed_cost_cents=300000}}\n"
        ));
    }
    source.push_str(&format!("\n[simulation]\nstart_year=2000\n[population]\nreference_year=2000\ninitial_residents={n}\n[population.jobs.market]\npositions={}\nannual_cents={pay}\n[population.assumptions]\ndefault_home={{units=150,capacity=5}}\n[[population.people]]\nid='probe'\nname='Probe'\nborn=1970\narrived=2000\nhousehold='probe-home'\npreferences={{strict=true,minutes={minutes}}}\n",n/3));
    if enabled {
        source.push_str(&quotes)
    }
    let mut sim = Simulation::new(parse(&source).unwrap(), vec![]).unwrap();
    sim.advance_one_year().unwrap();
    let t = Instant::now();
    let end = "2010".parse().unwrap();
    sim.advance_to(end).unwrap();
    let annual = t.elapsed().as_secs_f64() * 100.;
    let t = Instant::now();
    let city = sim.state_at(end).unwrap();
    let replay = t.elapsed().as_secs_f64() * 1000.;
    let p = city.population.unwrap();
    println!(
        "{n} {providers} {} {pay} {minutes} annual={annual:.2} replay={replay:.2} log={} probe={} jobs={}",
        args[2],
        serde_json::to_vec(sim.timeline()).unwrap().len(),
        p.households[&Id("probe-home".into())].grocery.reason,
        p.stats().employed
    );
}
