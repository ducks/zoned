use zoned::*;
const SRC: &str = include_str!("../../../examples/placeville/Zoned.toml");
fn build(s: &str) -> City {
    compile(parse(s).unwrap()).unwrap()
}

#[test]
fn city_snapshots() {
    let city = build(SRC);
    let files = artifacts(&city);
    for (s, expected) in [
        (
            &files["map.svg"],
            include_str!("../../../examples/placeville/map.svg"),
        ),
        (
            &render::sheet(&city, render::Theme::Light),
            include_str!("../../../examples/placeville/map-light.svg"),
        ),
    ] {
        let xml = roxmltree::Document::parse(s).unwrap();
        let mut ids = std::collections::BTreeSet::new();
        for id in xml.descendants().filter_map(|n| n.attribute("id")) {
            assert!(ids.insert(id))
        }
        assert!(s == expected, "review and regenerate survey sheet");
    }
    let manifest: serde_json::Value = serde_json::from_str(&files["manifest.json"]).unwrap();
    for name in ["report.json", "map.svg", "city.json"] {
        assert_eq!(
            manifest["blake3"][name],
            blake3::hash(files[name].as_bytes()).to_string()
        );
    }
    let (prefix, rest) = SRC.split_once("[[streets]]").unwrap();
    let (streets, tail) = rest.split_once("[[plazas]]").unwrap();
    let swapped = streets
        .split("[[streets]]")
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|s| format!("[[streets]]{s}"))
        .collect::<String>();
    assert!(files == artifacts(&build(&format!("{prefix}{swapped}[[plazas]]{tail}"))));
    assert!(files == artifacts(&build(SRC)));
}
#[test]
fn move_grocery() {
    let a = build(SRC);
    let b = build(&SRC.replace("at = [80, 20]", "at = [480, 120]"));
    let report = policy::evaluate(&a).remove(0);
    assert_eq!(
        (
            report.origins,
            report.reachable,
            report.within,
            report.violating
        ),
        (518, 518, 512, 6)
    );
    assert_eq!(policy::evaluate(&b)[0].within, 376);
    let changes = planning::diff(Some(&snapshot(&a)), &snapshot(&b)).unwrap();
    assert_eq!(changes.geometry, ["grocer"]);
    assert_eq!(changes.services, ["grocer"]);
    assert_eq!(
        changes.accessibility["grocery-access"]["trend"],
        "regression"
    );
}
#[test]
fn no_development_on_reservations() {
    let c = build(SRC);
    for e in c.entities.values() {
        if let Entity::Building {
            bounds: b, parcel, ..
        } = e
        {
            assert!(c.boundary.contains(b.min) && c.boundary.contains(b.max));
            assert!(matches!(
                c.entities[parcel],
                Entity::Parcel {
                    reserved_by: None,
                    ..
                }
            ));
            for r in c.entities.values() {
                match r {
                    Entity::Street(s) => assert!(!b.reserved(s)),
                    Entity::Plaza(p) => {
                        let Point(x, y) = p.center;
                        let dx = x - x.clamp(b.min.0, b.max.0);
                        let dy = y - y.clamp(b.min.1, b.max.1);
                        assert!(dx * dx + dy * dy > p.radius * p.radius);
                    }
                    _ => (),
                }
            }
        }
    }
}
