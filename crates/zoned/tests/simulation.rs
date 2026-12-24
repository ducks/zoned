use std::{fs, path::PathBuf};
use zoned::{simulation::*, *};
const BASE: &str = r#"schema_version=1
[city]
id="oak"
name="Oak"
seed=4
[boundary]
min=[-300,-300]
max=[300,300]
[simulation]
start_year=1900
end_year=2000
event_files=["history.toml"]
snapshot_interval=5
"#;
const DIST: &str = r#"[[events]]
id="district"
year=1900
priority=-2
action={type="district.establish",district={id="core",name="Centre",min=[0,0],max=[100,100],columns=1,rows=1}}
[[events]]
id="hall"
year=1900
priority=-1
action={type="building.construct",id="hall",parcel="core:block:0:0:lot:0:0",profile={name="Hall",use="commercial"}}
[[events]]
id="tea"
year=1900
action={type="business.open",id="tea",building="hall",name="Tea"}
"#;
struct Temp(PathBuf);
impl Temp {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("zt-{}-{name}", std::process::id()));
        fs::create_dir(&p).unwrap();
        fs::write(p.join("Zoned.toml"), BASE).unwrap();
        fs::write(p.join("history.toml"), DIST).unwrap();
        Self(p)
    }
    fn run(&self, y: i32) -> SimResult<Report> {
        simulate(
            &self.0,
            Run {
                until: Some(year(y)),
                ..Run::default()
            },
        )
    }
    fn dir(&self) -> PathBuf {
        self.0.join(".zoned/simulation")
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
fn year(y: i32) -> Year {
    Year::try_from(y).unwrap()
}
fn engine(events: &str) -> Simulation {
    Simulation::new(
        parse(BASE).unwrap(),
        parse_events("history.toml", events).unwrap(),
    )
    .unwrap()
}
#[test]
fn resume() {
    let p = Temp::new("resume");
    let a = p.run(1900).unwrap();
    assert_eq!(a.created, 14);
    assert_eq!(p.run(1900).unwrap().events_applied, 0);
    let r = p.run(1910).unwrap();
    assert_eq!(r.years_advanced, 10);
    let h = Archive::open(&p.0).unwrap();
    assert_eq!(h.verify().unwrap(), r.fingerprint);
    assert_eq!(
        snapshot(&h.state_at(year(1905)).unwrap()),
        snapshot(&h.replay(year(1905)).unwrap())
    );
    assert!(p.run(1901).is_err());
}
#[test]
fn atomic() {
    let bad = format!(
        "{DIST}\n[[events]]\nyear=1902\nid='a'\naction={{type='entity.rename',entity='hall',name='Old'}}\n[[events]]\nyear=1902\nid='b'\naction={{type='building.demolish',building='hall'}}"
    );
    let mut sim = engine(&bad);
    sim.advance_to(year(1901)).unwrap();
    let before = snapshot(sim.city());
    assert!(
        sim.advance_one_year()
            .unwrap_err()
            .to_string()
            .contains("occupied")
    );
    assert_eq!(snapshot(sim.city()), before);
    assert_eq!(sim.current(), Some(year(1901)));
    assert_eq!(sim.timeline().len(), 3);
    let p = Temp::new("rollback");
    p.run(1901).unwrap();
    let file = p.dir().join("manifest.json");
    let m = fs::read(&file).unwrap();
    fs::write(p.0.join("history.toml"), bad).unwrap();
    assert!(p.run(1920).is_err());
    assert_eq!(fs::read(file).unwrap(), m);
    fs::write(p.0.join("history.toml"), DIST).unwrap();
    p.run(1920).unwrap();
}
