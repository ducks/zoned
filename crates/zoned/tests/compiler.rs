use zoned::*;
const MIN: &str = include_str!("../../../examples/minimal/Zoned.toml");
#[test]
fn minimal() {
    let build = || artifacts(&compile(parse(MIN).unwrap()).unwrap());
    let files = build();
    assert_eq!(files, build());
    roxmltree::Document::parse(&files["map.svg"]).unwrap();
    assert!(files["city.json"].contains("local-east-north-mm"));
}
#[test]
fn diagnostics() {
    for (a, b, expected) in [
        ("seed", "sed", "unknown field"),
        ("mill", "high", "duplicate"),
        ("0, 180", "0, -180", "zero length"),
        ("240, 60", "301, 60", "outside"),
        ("version = 1", "version = 2", "schema_version"),
    ] {
        assert!(
            parse(&MIN.replace(a, b))
                .unwrap_err()
                .to_string()
                .contains(expected)
        );
    }
}
