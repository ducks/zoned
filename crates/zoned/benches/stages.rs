use std::{hint::black_box, time::Instant};
use zoned::*;

fn measure<T>(stage: &str, mut f: impl FnMut() -> T) {
    let mut times = vec![];
    for _ in 0..31 {
        let start = Instant::now();
        let result = black_box(f());
        times.push(start.elapsed().as_nanos());
        drop(result);
    }
    times.sort();
    println!("{stage:24} {:>9.2} µs", times[15] as f64 / 1000.);
}
fn main() {
    for (size, source) in [
        (
            "small",
            include_str!("../../../examples/neighborhoods/Zoned.toml"),
        ),
        (
            "medium",
            include_str!("../../../examples/placeville/Zoned.toml"),
        ),
    ] {
        let input = parse(source).unwrap();
        let c = compile(input.clone()).unwrap();
        let streets: Vec<_> = c
            .entities
            .values()
            .filter_map(|e| {
                if let Entity::Street(s) = e
                    && s.kind != Kind::Railway
                {
                    Some(s)
                } else {
                    None
                }
            })
            .collect();
        println!(
            "{size} · {} streets · {} edges",
            streets.len(),
            c.edges.len()
        );
        measure("Grid and subdivision", || generate(&input));
        measure("Intersections", || network::split(&streets).unwrap());
        measure("Walking graph", || network::construct(&c.entities).unwrap());
        measure("Accessibility", || policy::evaluate(&c));
        measure("Serialization", || json(&c));
        measure("SVG", || render::svg(&c));
    }
}
