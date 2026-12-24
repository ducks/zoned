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
fn extra(y: i32, id: &str, body: &str) -> String {
    format!("\n[[events]]\nyear={y}\nid='{id}'\naction={{{body}}}\n")
}
#[test]
fn validation_and_order() {
    for bad in [
        BASE.replace("1900", "2001"),
        BASE.replace("1900", "-1"),
        BASE.replace("=5", "=0"),
        BASE.replace("history.toml", "../a"),
        BASE.replace("[simulation]", "[simulation]\ntick='month'"),
    ] {
        assert!(parse(&bad).is_err(), "{bad}")
    }
    let p = Temp::new("bad-file");
    fs::remove_file(p.0.join("history.toml")).unwrap();
    assert!(
        p.run(1900)
            .unwrap_err()
            .to_string()
            .contains("history.toml")
    );
    for invalid in [
        DIST.replace("id=\"tea\"", "id=\"hall\""),
        DIST.replace("1900", "1899"),
        DIST.replace("1900", "2001"),
    ] {
        assert!(
            Simulation::new(parse(BASE).unwrap(), parse_events("t", &invalid).unwrap()).is_err()
        );
    }
    let mut e = engine(&DIST.replace("priority=-1", "priority=9"));
    assert!(e.advance_one_year().is_err());
    assert_eq!(e.current(), None);
    let a = extra(1900, "aa", "type='milestone',title='First'");
    let b = extra(1900, "zz", "type='milestone',title='Last'");
    let mut left = engine(&format!("{a}{DIST}{b}"));
    let mut right = engine(&format!("{b}{a}{DIST}"));
    for e in [&mut left, &mut right] {
        e.advance_one_year().unwrap();
    }
    assert_eq!(json(&left.timeline()), json(&right.timeline()));
    assert_eq!(
        left.timeline()
            .iter()
            .map(|e| e.id.0.as_str())
            .collect::<Vec<_>>(),
        ["district", "hall", "aa", "tea", "zz"]
    );
}
#[test]
fn lifecycle() {
    let closed = String::from(DIST) + &extra(1900, "x", "type='business.close',business='tea'");
    let vacant = closed.clone() + &extra(1900, "y", "type='building.demolish',building='hall'");
    let mut e = engine(&vacant);
    e.advance_to(year(1910)).unwrap();
    assert_eq!(e.history(&Id("hall".into())).count(), 4);
    assert!(!e.city().entities.contains_key(&Id("hall".into())));
    for (src, body) in [
        (
            DIST,
            "type='business.open',id='tea',building='hall',name='Duplicate'",
        ),
        (
            DIST,
            "type='business.relocate',business='tea',building='missing'",
        ),
        (
            DIST,
            "type='business.open',id='other',building='missing',name='Oops'",
        ),
        (
            DIST,
            "type='building.construct',id='other',parcel='core:block:0:0:lot:0:0',profile={name='Twice',use='commercial'}",
        ),
        (
            DIST,
            "type='district.rezone',district='shore',zoning='residential'",
        ),
        (DIST, "type='street.remove',street='core:y:0'"),
        (
            DIST,
            "type='building.change_use',building='hall',use='residential'",
        ),
        (&closed, "type='business.close',business='tea'"),
        (
            &closed,
            "type='business.open',id='tea',building='hall',name='Duplicate'",
        ),
        (&vacant, "type='building.demolish',building='hall'"),
        (
            &vacant,
            "type='building.construct',id='hall',parcel='core:block:0:0:lot:0:0',profile={name='Reuse',use='civic'}",
        ),
    ] {
        let mut e = engine(&(src.to_owned() + &extra(1901, "bad", body)));
        let err = e.advance_to(year(1901)).unwrap_err().to_string();
        assert!(
            err.contains("1901") && err.contains("bad") && err.contains("history.toml"),
            "{err}"
        );
    }
}
#[test]
fn policies_and_zoning() {
    let rules = DIST.to_owned()
        + &extra(
            1901,
            "zone",
            "type='district.rezone',district='core',zoning='industrial'",
        )
        + &extra(
            1902,
            "rule",
            "type='policy.enact',policy={id='walk',minutes=4,kind='maximum_walk_time',version=1,destination='food'}",
        )
        + &extra(1904, "cancel", "type='policy.repeal',policy='walk'");
    let mut e = engine(
        &(rules
            + &extra(
                1905,
                "bad",
                "type='building.construct',id='home',parcel='core:block:0:0:lot:0:1',profile={name='Home',use='residential'}",
            )),
    );
    assert!(e.advance_to(year(1905)).is_err());
    assert_eq!(e.current(), Some(year(1904)));
    assert!(e.city().entities.contains_key(&Id("tea".into())));
    assert_eq!(policy::evaluate(&e.state_at(year(1903)).unwrap()).len(), 1);
    assert!(policy::evaluate(e.city()).is_empty());
}
#[test]
fn drift_and_future() {
    let p = Temp::new("drift");
    let file = p.0.join("history.toml");
    let baseline = p.run(1910).unwrap();
    fs::write(&file, format!("# comment\n{DIST}")).unwrap();
    assert_eq!(p.run(1910).unwrap().fingerprint, baseline.fingerprint);
    for v in [
        DIST.replace("Tea", "Tee"),
        DIST.to_owned() + &extra(1904, "past", "type='milestone',title='Past'"),
        DIST.split("id=\"tea\"")
            .next()
            .unwrap()
            .trim_end_matches("[[events]]\n")
            .to_owned(),
    ] {
        fs::write(&file, v).unwrap();
        assert!(matches!(p.run(1911), Err(Failure::Drift(_))));
    }
    fs::write(
        &file,
        DIST.to_owned() + &extra(1911, "future", "type='milestone',title='Future'"),
    )
    .unwrap();
    assert_eq!(p.run(1911).unwrap().events_applied, 1);
    for src in [
        BASE.replace("seed=4", "seed=40"),
        BASE.replace("[simulation]", "[simulation]\nseed=90"),
        BASE.replace("Oak", "New Oak"),
    ] {
        fs::write(p.0.join("Zoned.toml"), src).unwrap();
        assert!(matches!(p.run(1912), Err(Failure::Drift(_))));
    }
    fs::write(&file, "broken").unwrap();
    assert!(Archive::open(&p.0).unwrap().verify().is_ok());
}
fn objects(p: &Temp, kind: &str) -> Vec<PathBuf> {
    fs::read_dir(p.dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|path| {
            path.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with(kind)
        })
        .collect()
}
#[test]
fn interrupted_and_corrupt() {
    let p = Temp::new("recovery");
    p.run(1910).unwrap();
    let lock = fs::OpenOptions::new()
        .append(true)
        .open(p.dir().join("writer.lock"))
        .unwrap();
    lock.try_lock().unwrap();
    assert!(p.run(1911).unwrap_err().to_string().contains("lock"));
    drop(lock);
    fs::write(p.dir().join(".pending"), b"{").unwrap();
    fs::write(p.dir().join("events-uncommitted.json"), b"[").unwrap();
    let hash = p.run(1911).unwrap().fingerprint;
    for path in objects(&p, "snapshot-") {
        fs::write(path, "{}").unwrap()
    }
    let h = Archive::open(&p.0).unwrap();
    assert_eq!(
        fingerprint(h.current(), &h.state_at(h.current()).unwrap()),
        hash
    );
    for path in objects(&p, "snapshot-") {
        fs::remove_file(path).unwrap()
    }
    assert_eq!(
        fingerprint(h.current(), &h.state_at(h.current()).unwrap()),
        hash
    );
    for kind in ["events-", "genesis-", "manifest"] {
        let path = objects(&p, kind)
            .into_iter()
            .find(|p| !p.ends_with("events-uncommitted.json"))
            .unwrap();
        let bytes = fs::read(&path).unwrap();
        fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
        assert!(Archive::open(&p.0).is_err());
        assert!(p.run(1912).is_err());
        fs::write(&path, bytes).unwrap();
    }
}
#[test]
fn snapshot_independence() {
    let mut fingerprints = vec![];
    for n in [1, 7, 50] {
        let p = Temp::new(&format!("interval-{n}"));
        fs::write(
            p.0.join("Zoned.toml"),
            BASE.replace("interval=5", &format!("interval={n}")),
        )
        .unwrap();
        let r = p.run(1912).unwrap();
        assert_eq!(r.snapshots.len(), 12 / n + 1);
        let h = Archive::open(&p.0).unwrap();
        fingerprints.push((r.fingerprint, json(&h.timeline())));
    }
    assert!(fingerprints.windows(2).all(|w| w[0] == w[1]));
}
proptest::proptest! {
 #![proptest_config(proptest::test_runner::Config::with_cases(32))]
 #[test]
 fn ordered_replay(years in proptest::collection::vec(1900i32..1920,1..20),cut in 1900i32..1920){
 let events:Vec<_>=years.iter().enumerate().map(|(i,&y)|extra(y,&format!("z-{i}"),&format!("type='entity.rename',entity='tea',name='Shop {i}'"))).collect();
 let mut a=engine(&(DIST.to_owned()+&events.concat()));
 let mut b=engine(&(DIST.to_owned()+&events.into_iter().rev().collect::<String>()));
 a.advance_to(year(cut)).unwrap();
 let mid=snapshot(a.city());
 let left=a.advance_to(year(1920)).unwrap();
 let right=b.advance_to(year(1920)).unwrap();
 assert_eq!(left.fingerprint,right.fingerprint);
 assert_eq!(mid,snapshot(&b.state_at(year(cut)).unwrap()));
 }
}
#[test]
fn genesis_demolition_and_reference_protection() {
    let p = Temp::new("genesis");
    let src = include_str!("../../../examples/neighborhoods/Zoned.toml").to_owned()
        + &BASE[BASE.find("[simulation]").unwrap()..];
    fs::write(p.0.join("Zoned.toml"), src).unwrap();
    let file = p.0.join("history.toml");
    fs::write(
        &file,
        extra(1900, "remove", "type='street.remove',street='pier'"),
    )
    .unwrap();
    assert!(
        p.run(1900)
            .unwrap_err()
            .to_string()
            .contains("depends on pier")
    );
    let id = "east:block:0:0:lot:0:0:home";
    let demolish = extra(
        1901,
        "demolish",
        &format!("type='building.demolish',building='{id}'"),
    );
    fs::write(&file, &demolish).unwrap();
    p.run(1901).unwrap();
    p.run(1910).unwrap();
    let h = Archive::open(&p.0).unwrap();
    let key = Id(id.into());
    assert!(h.genesis().entities.contains_key(&key));
    assert!(!h.state_at(year(1910)).unwrap().entities.contains_key(&key));
    assert_eq!(
        h.history(&key, year(1910)).unwrap().status,
        simulation::Status::Demolished
    );
}
#[test]
fn rename_and_policy_inputs_are_historical() {
    let p = Temp::new("rename");
    let text = DIST.to_owned()
        + &extra(
            1905,
            "change",
            "type='entity.rename',entity='tea',name='Tea House'",
        )
        + &extra(
            1906,
            "move",
            "type='business.relocate',business='tea',building='hall'",
        );
    fs::write(p.0.join("history.toml"), text).unwrap();
    p.run(1907).unwrap();
    let h = Archive::open(&p.0).unwrap();
    let name = |y| match &h.state_at(year(y)).unwrap().entities[&Id("tea".into())] {
        Entity::Business(b) => b.name.clone(),
        _ => panic!(),
    };
    assert_eq!(name(1904), "Tea");
    assert_eq!(name(1906), "Tea House");
    assert_eq!(
        h.history(&Id("tea".into()), year(1906))
            .unwrap()
            .events
            .len(),
        3
    );
}
