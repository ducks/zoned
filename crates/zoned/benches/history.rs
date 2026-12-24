use std::{fs, hint::black_box, path::Path, time::Instant};
use zoned::{simulation::*, *};
fn measure<T>(stage: &str, mut f: impl FnMut() -> T) {
    let mut times = vec![];
    for _ in 0..11 {
        let start = Instant::now();
        let result = black_box(f());
        times.push(start.elapsed().as_nanos());
        drop(result);
    }
    times.sort();
    println!("{stage:32} {:>10.2} µs", times[5] as f64 / 1000.);
}
fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/placeville-history");
    let cfg = parse(&fs::read_to_string(root.join("Zoned.toml")).unwrap()).unwrap();
    let schedule = load_schedule(&root, &cfg).unwrap();
    let dir = std::env::temp_dir().join(format!("zoned-history-bench-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("history")).unwrap();
    fs::copy(root.join("Zoned.toml"), dir.join("Zoned.toml")).unwrap();
    for e in fs::read_dir(root.join("history")).unwrap() {
        let e = e.unwrap();
        fs::copy(e.path(), dir.join("history").join(e.file_name())).unwrap();
    }
    simulate(&dir, Run::default()).unwrap();
    let h = Archive::open(&dir).unwrap();
    measure("Placeville 137 years", || {
        Simulation::new(cfg.clone(), schedule.clone())
            .unwrap()
            .advance_to(h.current())
            .unwrap()
    });
    measure("Open + check archive", || Archive::open(&dir).unwrap());
    measure("Replay 2026 from genesis", || {
        h.replay(h.current()).unwrap()
    });
    measure("2026 via 2020 snapshot", || {
        h.state_at(h.current()).unwrap()
    });
    measure("Station history", || {
        h.history(&Id("mainline-station".into()), h.current())
            .unwrap()
    });
    measure("29 historical SVGs", || {
        h.series(h.start(), h.current(), 5, |y, c| {
            black_box(render::historical(c, render::Theme::Dark, y));
            Ok(())
        })
        .unwrap()
    });
    let events: Vec<_> = (0..5000)
        .map(|i| Scheduled {
            source: "benchmark".into(),
            event: Event {
                id: Id(format!("event-{i}")),
                year: h.start().advance(i % 137).unwrap(),
                priority: 0,
                description: None,
                action: Action::Milestone {
                    entity: None,
                    title: format!("Record {i}"),
                },
            },
        })
        .collect();
    measure("5000 annotations / 137 years", || {
        Simulation::new(cfg.clone(), events.clone())
            .unwrap()
            .advance_to(h.current())
            .unwrap()
    });
    fs::remove_dir_all(dir).unwrap();
}
