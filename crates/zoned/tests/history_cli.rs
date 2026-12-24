//! Run independent processes with separate projects. Never mutate the reference fixture.
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use zoned::{simulation::*, *};
struct Project(PathBuf);
impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
impl Project {
    fn new(id: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("placeville-{id}-{}", std::process::id()));
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/placeville-history");
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("history")).unwrap();
        fs::copy(base.join("Zoned.toml"), dir.join("Zoned.toml")).unwrap();
        for e in fs::read_dir(base.join("history")).unwrap() {
            let e = e.unwrap();
            fs::copy(e.path(), dir.join("history").join(e.file_name())).unwrap();
        }
        Self(dir)
    }
    fn call(&self, args: &str, code: i32) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_zoned"))
            .arg("-C")
            .arg(&self.0)
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(code),
            "{args} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(if code == 0 {
            output.stdout
        } else {
            output.stderr
        })
        .unwrap()
    }
    fn value(&self, args: &str) -> Value {
        serde_json::from_str(&self.call(&format!("{args} --json"), 0)).unwrap()
    }
    fn bytes(&self) -> BTreeMap<std::ffi::OsString, Vec<u8>> {
        fs::read_dir(self.0.join(".zoned/simulation"))
            .unwrap()
            .map(|entry| {
                let e = entry.unwrap();
                (e.file_name(), fs::read(e.path()).unwrap())
            })
            .collect()
    }
}
#[test]
fn placeville_across_processes() {
    let a = Project::new("full");
    let b = Project::new("resume");
    let c = Project::new("stages");
    let dry = a.value("simulate --dry-run");
    assert!(!a.0.join(".zoned").exists());
    assert_eq!(dry, a.value("simulate"));
    assert_eq!(dry["events_applied"], 86);
    assert_eq!(dry["years_advanced"], 137);
    assert_eq!(b.value("simulate --until 1950")["years_advanced"], 61);
    b.call("timeline", 0);
    assert!(
        b.call("history mainline-station", 0)
            .contains("Union Station")
    );
    b.call("render --year 1920", 0);
    b.call("simulate --until 2026", 0);
    c.call("simulate --years 11", 0);
    for y in [1920, 1975, 2026] {
        c.call(&format!("simulate --until {y}"), 0);
    }
    let before = b.bytes();
    assert!(a.bytes() == before && c.bytes() == before);
    for y in [
        1890, 1891, 1892, 1900, 1949, 1950, 1951, 1975, 1979, 1980, 2026,
    ] {
        let q = format!("inspect --year {y}");
        assert!(a.call(&q, 0) == b.call(&q, 0));
        assert_eq!(
            a.value(&format!("analyze --year {y}")),
            b.value(&format!("analyze --year {y}"))
        );
    }
    assert_eq!(
        b.value("replay --verify")["fingerprint"],
        dry["fingerprint"]
    );
    assert_eq!(b.value("history warehouse")["status"], "demolished");
    assert_eq!(
        b.value("history warehouse --year 1913")["status"],
        "not_yet_created"
    );
    assert_eq!(b.value("history warehouse --year 1978")["status"], "active");
    assert_eq!(b.value("history mainline-coffee")["created"], 1974);
    assert_eq!(b.value("history live-noods")["created"], 1994);
    assert_eq!(b.value("history lunch")["status"], "closed");
    assert_eq!(
        b.value("timeline --type business.open --entity mainline-station")
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        b.value("inspect building mainline-station --year 1920")["profile"]["name"],
        "Placeville Union Station"
    );
    let diff = b.value("diff --from 1950 --to 2026");
    for list in ["added", "modified", "removed"] {
        assert!(
            !diff[list]
                .as_array()
                .unwrap()
                .contains(&Value::from("lunch"))
        )
    }
    assert_eq!(
        b.value("timeline --from 1951 --to 2026 --entity lunch")
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        b.call("analyze --from 1890 --to 2026 --step 10 --csv", 0)
            .lines()
            .count(),
        16
    );
    assert_eq!(
        b.value("analyze --year 1950")["policies"],
        serde_json::json!([])
    );
    assert_eq!(
        b.value("analyze --year 2026")["policies"][0]["policy"]["minutes"],
        10
    );
    let frames = b.value("render --from 1890 --to 2026 --step 10 --output-dir dist/history");
    assert_eq!(frames.as_array().unwrap().len(), 15);
    assert_eq!(frames[14], "placeville-2026.svg");
    let svg = |name: &str| {
        fs::read_to_string(b.0.join(format!("dist/history/placeville-{name}.svg"))).unwrap()
    };
    let early = svg("1890");
    let late = svg("2026");
    assert!(!early.contains("Mainline Coffee") && late.contains("Mainline Coffee"));
    assert!(!late.contains("home-warehouse") && svg("1950").contains("home-warehouse"));
    for (y, sheet) in [(1890, early), (2026, late)] {
        let doc = roxmltree::Document::parse(&sheet).unwrap();
        assert_eq!(
            doc.root_element().attribute("viewBox"),
            Some("0 0 1600 1040")
        );
        assert!(sheet.contains(&format!("survey · {y}")));
    }
    b.call("render --year 2026 --theme light", 0);
    for cmd in [
        "history unknown",
        "inspect --year 1889",
        "analyze --year 2027",
        "render --from 1910 --to 1920 --step 0",
        "simulate --until 1950",
    ] {
        b.call(cmd, 1);
    }
    for cmd in [
        "simulate --years 1 --until 1950",
        "render --year 1910 --from 1910 --to 1920",
        "analyze --from 1950",
        "diff --to 2026",
    ] {
        b.call(cmd, 2);
    }
    b.call("plan", 0);
    let plan = b.value("plan");
    b.call(
        &format!("apply --plan {}", plan["token"].as_str().unwrap()),
        0,
    );
    b.call("build", 0);
    assert!(before == b.bytes());
}
#[test]
fn direct_against_replay_and_cache() {
    let p = Project::new("direct");
    p.call("simulate", 0);
    let h = Archive::open(&p.0).unwrap();
    let cfg = parse(&fs::read_to_string(p.0.join("Zoned.toml")).unwrap()).unwrap();
    let events = load_schedule(&p.0, &cfg).unwrap();
    let mut sim = Simulation::new(cfg, events).unwrap();
    for n in [
        1890, 1891, 1892, 1909, 1910, 1911, 1950, 1978, 1979, 1980, 2007, 2008, 2018, 2026,
    ] {
        let y = Year::try_from(n).unwrap();
        let hash = sim.advance_to(y).unwrap().fingerprint;
        assert_eq!(hash, fingerprint(y, &h.state_at(y).unwrap()));
        assert_eq!(hash, fingerprint(y, &h.replay(y).unwrap()));
        assert_eq!(
            render::svg(sim.city()),
            render::svg(&h.state_at(y).unwrap())
        );
    }
}
#[test]
fn rebuild_is_explicit() {
    let p = Project::new("rebuild");
    p.call("simulate --until 1900", 0);
    let old = p.bytes();
    let file = p.0.join("history/1890-founding.toml");
    let src = fs::read_to_string(&file)
        .unwrap()
        .replace("Ticket Hut", "Ticket Office");
    fs::write(&file, &src).unwrap();
    assert!(p.call("simulate --years 1", 1).contains("rebuild"));
    assert!(old == p.bytes());
    fs::write(
        &file,
        src.replace("building = \"ticket-hut\"", "building = \"absent\""),
    )
    .unwrap();
    p.call("simulate --rebuild", 1);
    assert!(p.call("history ticket-hut", 0).contains("Ticket Hut"));
    fs::write(&file, src).unwrap();
    let result = p.value("simulate --rebuild --until 1900");
    assert!(p.call("history ticket-hut", 0).contains("Ticket Office"));
    assert_eq!(
        p.value("replay --verify")["fingerprint"],
        result["fingerprint"]
    );
}
