use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};
use zoned::{simulation::Archive, *};
const TINY: &str = include_str!("../../../examples/last-home/Zoned.toml");
struct Project(PathBuf);
impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
impl Project {
    fn new(tag: &str, text: &str) -> Self {
        let p = Self(std::env::temp_dir().join(format!("life-{tag}-{}", std::process::id())));
        fs::create_dir(&p.0).unwrap();
        p.write(text);
        p
    }
    fn write(&self, text: &str) {
        fs::write(self.0.join("Zoned.toml"), text).unwrap()
    }
    fn run(&self, args: &str, code: i32) -> Value {
        let o = Command::new(env!("CARGO_BIN_EXE_zoned"))
            .arg("-C")
            .arg(&self.0)
            .arg("--json")
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(code),
            "{args} {}",
            String::from_utf8_lossy(&o.stderr)
        );
        serde_json::from_slice(if o.status.success() || code == 3 {
            &o.stdout
        } else {
            &o.stderr
        })
        .unwrap()
    }
    fn get(&self, args: &str) -> Value {
        self.run(args, 0)
    }
}
#[test]
fn planning() {
    let p = Project::new("plan", TINY);
    assert_eq!(p.run("validate", 3)["population"][0]["blocks"], true);
    let plan = p.get("plan");
    let token = plan["token"].as_str().unwrap();
    p.run(&format!("apply --plan {token}"), 3);
    assert!(!p.0.join(".zoned/state.json").exists());
    let ok = TINY.replace("threshold = 0", "threshold = 1");
    p.write(&ok);
    p.run(&format!("apply --plan {token}"), 1);
    let plan = p.get("plan");
    let token = plan["token"].as_str().unwrap();
    p.get(&format!("apply --plan {token}"));
    let old = fs::read(p.0.join(".zoned/state.json")).unwrap();
    p.write(&ok.replace("units=1", "units=2"));
    let changed = p.get("plan");
    assert_eq!(
        changed["changes"]["population"]["accommodated"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    p.run(&format!("apply --plan {token}"), 1);
    assert_eq!(old, fs::read(p.0.join(".zoned/state.json")).unwrap());
}
#[test]
fn archive_and_cli() {
    let source =
        format!("{TINY}\n[simulation]\nstart_year=1999\nend_year=2010\nsnapshot_interval=2\n")
            .replace("threshold = 0", "threshold = 1");
    let p = Project::new("archive", &source);
    let a = Project::new("direct", &source);
    let expected = a.get("simulate");
    let dry = p.get("simulate --dry-run");
    assert_eq!(expected, dry);
    assert!(!p.0.join(".zoned").exists());
    p.get("simulate --until 2003");
    let token = p.get("plan");
    p.get("simulate --years 2");
    p.run(
        &format!("apply --plan {}", token["token"].as_str().unwrap()),
        1,
    );
    assert_eq!(p.get("simulate")["fingerprint"], expected["fingerprint"]);
    let path = p.0.join(".zoned/simulation/manifest.json");
    let before = fs::read(&path).unwrap();
    assert_eq!(
        p.get("replay --verify")["fingerprint"],
        expected["fingerprint"]
    );
    assert_eq!(p.get("timeline"), a.get("timeline"));
    assert_eq!(
        p.get("population --from 1999 --to 2010 --step 1")
            .as_array()
            .unwrap()
            .len(),
        11
    );
    assert_eq!(p.get("inspect citizen two --year 2002")["age"], 32);
    assert!(p.get("routine two --day 1").is_array());
    assert!(p.get("history blue").is_array());
    assert_eq!(p.get("population households --unhoused")[0]["id"], "red");
    assert!(p.get("explain one")["rules"].is_object());
    assert_eq!(
        p.get("inspect household blue")["household"]["members"][0],
        "two"
    );
    assert_eq!(
        p.get("diff --from 2001 --to 2007")["population"]["after"]["residents"],
        2
    );
    assert_eq!(
        p.get("impact --from 2001 --to 2007")["impact"]["before"]["residents"],
        2
    );
    p.run("inspect citizen two --year 1999", 1);
    assert_eq!(
        p.get("activity --day 1 --at 08:30")["scheduled"]["unknown"],
        1
    );
    p.run("activity --day 1 --at 24:00", 1);
    assert_eq!(
        p.get("inspect building court:block:0:0:lot:0:0:home --year 2004")["occupancy"]["households"]
            [0],
        "blue"
    );
    let h = Archive::open(&p.0).unwrap();
    for year in 1999..=2010 {
        let y = year.try_into().unwrap();
        assert_eq!(
            snapshot(&h.state_at(y).unwrap()),
            snapshot(&h.replay(y).unwrap())
        )
    }
    p.write(&source.replace("seed = 7", "seed = 8"));
    p.run("simulate", 1);
    assert_eq!(fs::read(&path).unwrap(), before);
    p.write(&source.replace("snapshot_interval=2", "snapshot_interval=3"));
    assert_eq!(
        p.get("simulate --rebuild")["fingerprint"],
        expected["fingerprint"]
    );
}
#[test]
fn failed_annual_transaction() {
    let source = format!(
        "{TINY}\n[simulation]\nstart_year=2000\nend_year=2004\n[[population.orders]]\nyear=2003\ncitizen='one'\njoin='green'\nhome='missing'"
    );
    let p = Project::new("rollback", &source);
    p.get("simulate --until 2002");
    let before = p.get("replay --verify");
    p.run("simulate", 1);
    assert_eq!(before, p.get("replay --verify"));
    p.write(&source.replace("home='missing'", ""));
    p.get("simulate --rebuild");
    assert_eq!(
        p.get("inspect citizen one")["citizen"]["household"],
        "green"
    );
}
