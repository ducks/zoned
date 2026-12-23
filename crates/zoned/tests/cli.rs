use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use zoned::*;
fn run(root: &Path, args: &[&str], code: i32) -> String {
    let r = Command::new(env!("CARGO_BIN_EXE_zoned"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        r.status.code(),
        Some(code),
        "{args:?} {}",
        String::from_utf8_lossy(&r.stderr)
    );
    String::from_utf8(r.stdout).unwrap()
}
struct Project(PathBuf);
impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
fn project(name: &str) -> Project {
    let p = std::env::temp_dir().join(format!("zoned-{name}-{}", std::process::id()));
    fs::create_dir(&p).unwrap();
    Project(p)
}
#[test]
fn cli() {
    let a = project("a");
    let b = project("b");
    for d in [&a.0, &b.0] {
        run(d, &["init", "town"], 0);
        run(d, &["init", "town"], 1);
        let p = d.join("town");
        run(&p, &["check"], 0);
        run(&p, &["build"], 0);
        run(&p, &["inspect", "street", "mill"], 0);
        assert!(!p.join(".zoned/state.json").exists());
    }
    let p = a.0.join("town");
    for name in ["city.json", "map.svg", "report.json", "manifest.json"] {
        let f = format!("town/.zoned/build/{name}");
        assert_eq!(
            fs::read(a.0.join(&f)).unwrap(),
            fs::read(b.0.join(f)).unwrap()
        );
    }
    let plan =
        || serde_json::from_str::<serde_json::Value>(&run(&p, &["plan", "--json"], 0)).unwrap();
    let first = plan();
    let accept = |v: &serde_json::Value, code| {
        run(&p, &["apply", "--plan", v["token"].as_str().unwrap()], code)
    };
    accept(&first, 0);
    let old = fs::read(p.join(".zoned/state.json")).unwrap();
    assert_eq!(old, fs::read(p.join(".zoned/build/city.json")).unwrap());
    assert_eq!(
        plan()["changes"],
        serde_json::to_value(planning::Changes::default()).unwrap()
    );
    let next = plan();
    let source = p.join("Zoned.toml");
    fs::write(
        &source,
        fs::read_to_string(&source)
            .unwrap()
            .replace("Mill Road", "Pier Road"),
    )
    .unwrap();
    accept(&next, 1);
    assert_eq!(old, fs::read(p.join(".zoned/state.json")).unwrap());
    let updated = plan();
    assert_eq!(updated["changes"]["modified"][0], "mill");
    accept(&updated, 0);
    accept(&updated, 1);
    assert_eq!(
        old,
        fs::read(p.join(format!(".zoned/state-{}.json", blake3::hash(&old)))).unwrap()
    );
    fs::write(
        &source,
        include_str!("../../../examples/neighborhoods/Zoned.toml"),
    )
    .unwrap();
    run(&p, &["validate"], 3);
    accept(&plan(), 3);
}
#[test]
fn semantic() {
    let s = include_str!("../../../examples/neighborhoods/Zoned.toml");
    let snap = |s: &str| snapshot(&compile(parse(s).unwrap()).unwrap());
    let a = snap(s);
    let b = snap(&s.replace("from = [40,0]", "from = [-240,0]"));
    assert_eq!(
        planning::diff(Some(&a), &b).unwrap().accessibility["food"]["trend"],
        "improvement"
    );
    assert_eq!(
        planning::diff(Some(&b), &a).unwrap().accessibility["food"]["trend"],
        "regression"
    );
}
