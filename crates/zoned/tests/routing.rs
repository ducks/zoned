use zoned::{network::*, policy::*, *};
const TWO: &str = include_str!("../../../examples/neighborhoods/Zoned.toml");
const MIN: &str = include_str!("../../../examples/minimal/Zoned.toml");
fn city(s: &str) -> City {
    compile(parse(s).unwrap()).unwrap()
}
fn report(s: &str) -> Report {
    evaluate(&city(s)).remove(0)
}
#[test]
fn disconnected_and_connected() {
    let r = report(TWO);
    assert_eq!(r.status, Status::Fail);
    assert_eq!(r.unreachable, 36);
    assert_eq!(r.reachable, r.within);
    assert_eq!(r.violating, 36);
    let connected = TWO.replace("from = [40,0]", "from = [-240,0]");
    let r = report(&connected);
    assert_eq!(r.status, Status::Pass);
    assert_eq!(r.coverage_percent, Some(100.0));
    let short = report(&connected.replace("minutes = 10", "minutes = 1"));
    assert!(short.within > 0 && short.within < short.origins);
    assert_eq!(short.unreachable, 0);
    let absent = report(&TWO.replace("[\"grocery\"]", "[]"));
    assert_eq!(absent.unreachable, absent.origins);
    assert_eq!(absent.worst_reachable_seconds, None);
    assert!(parse(include_str!("../../../examples/invalid/Zoned.toml")).is_err());
}
#[test]
fn empty() {
    let r = report(&format!(
        "{MIN}\n[[policies]]{}",
        TWO.split("[[policies]]").nth(1).unwrap()
    ));
    assert_eq!(r.status, Status::Unevaluated);
    assert_eq!(r.coverage_percent, None);
    assert!(r.blocks())
}
#[test]
fn crossings() {
    let c = city(MIN);
    assert_eq!(c.edges.len(), 4);
    let end = Node(Point(0, 180000), 0);
    let start = Node(Point(-240000, -60000), 0);
    assert_eq!(distances(&c.edges, [start])[&end], 427386);
    let bridge = city(&MIN.replace("kind =", "level = 1\nkind ="));
    assert_eq!(bridge.edges.len(), 2);
    assert!(!distances(&bridge.edges, [Node(start.0, 1)]).contains_key(&end));
    let tee = city(&MIN.replace("0, -180", "0, 0"));
    assert_eq!(tee.edges.len(), 3);
    let overlap = MIN
        .replace("-240, -60", "0, -50")
        .replace("240, 60", "0, 50");
    assert!(parse(&overlap).unwrap_err().to_string().contains("overlap"));
    let fractional = MIN.replace("-240, -60", "-1, 0").replace("240, 60", "2, 1");
    assert!(
        parse(&fractional)
            .unwrap_err()
            .to_string()
            .contains("precision")
    );
}
#[test]
fn boundary_is_inclusive() {
    let mut c = city(TWO);
    c.walking_mm_s = 1000;
    c.policies[0].minutes = 1;
    let node = Point(140000, 0);
    c.entities.insert(
        Id("test".into()),
        Entity::Building {
            profile: None,
            parcel: Id("synthetic".into()),
            bounds: c.boundary,
            door: Point(node.0, 60000),
            frontage: node,
        },
    );
    let affected = |c: &City| evaluate(c)[0].affected.contains(&Id("test".into()));
    assert!(!affected(&c));
    c.walking_mm_s = 999;
    assert!(affected(&c));
}
#[test]
fn warning_and_multiple_providers() {
    let s = TWO.replace("minutes = 10", "minutes = 10\nseverity = \"warning\"");
    assert!(!report(&s).blocks());
    let more = format!(
        "{s}\n[[businesses]]\nid='second'\nname='West side'\nstreet='pier'\nat=[40,0]\nservices=['grocery']"
    );
    let old = report(&s);
    let new = report(&more);
    assert!(
        old.distances_mm
            .iter()
            .any(|(id, d)| new.distances_mm[id] < *d)
    );
    assert_eq!(old.unreachable, new.unreachable);
}
