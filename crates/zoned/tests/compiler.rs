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
const GRID: &str = include_str!("../../../examples/neighborhoods/Zoned.toml");
fn city(s: &str) -> City {
    compile(parse(s).unwrap()).unwrap()
}
#[test]
fn locality() {
    let grid = GRID.split("[[streets]]").next().unwrap();
    let base = city(grid);
    let west = city(GRID.split("[[districts]]\nid = \"west\"").next().unwrap());
    for (id, e) in west.entities {
        assert_eq!(base.entities[&id], e);
    }
    let other = city(&grid.replace("seed = 9", "seed = 10"));
    assert_eq!(
        base.entities.keys().collect::<Vec<_>>(),
        other.entities.keys().collect::<Vec<_>>()
    );
    assert_ne!(base.entities, other.entities);
    assert_eq!(city(MIN).entities, city(&MIN.replace("42", "5")).entities);
    assert!(parse(&GRID.replace("columns = 2", "columns = 6")).is_err());
}
proptest::proptest! {
 #[test]
 fn lots(seed in 0..1000000, width in 124..299, rows in 1usize..=7){
 let src=GRID.split("[[streets]]").next().unwrap().replace("seed = 9",&format!("seed = {seed}")).replace("[240,120]",&format!("[{width},120]")).replace("rows = 3",&format!("rows = {rows}"));
 let c=city(&src);
 let mut prior:Vec<Rect>=vec![];
 for e in c.entities.values(){
 match e{
 Entity::Building{parcel,bounds:b,..}=>{
 let Entity::Parcel{bounds:p,reserved_by:None,..}=c.entities[parcel] else{panic!()};
 assert!(p.contains(b.min)&&p.contains(b.max)&&b.max.0>b.min.0&&b.max.1>b.min.1);
 for street in c.entities.values(){if let Entity::Street(s)=street{assert!(!b.reserved(s))}}
 }
 Entity::Parcel{bounds:b,..}=>{
 for p in &prior{assert!(b.min.0>=p.max.0||b.min.1>=p.max.1||b.max.0<=p.min.0||b.max.1<=p.min.1)}
 prior.push(*b);
 }
 _=>()
 }
 }
 assert_eq!(prior.len(),24*rows);
 }
}
#[test]
fn extreme_and_invalid_input() {
    for bad in [
        MIN.replace("0, 180", "0, -9223372036854775808"),
        MIN.replace("radius = 18", "radius = 0"),
        MIN.replace("seed = 42", "seed = 42\nwalking_mm_s = 0"),
        GRID.replace("[40,-120]", "[-50,-120]"),
        GRID.replace("rows = 3", "rows = 0"),
    ] {
        assert!(parse(&bad).is_err());
    }
    let error = parse(&MIN.replace("seed", "sed")).unwrap_err().to_string();
    assert!(error.contains("line 5"), "{error}");
    let s = render::svg(&city(&MIN.replace("Ford", "A & B <C>")));
    assert!(s.contains("A &amp; B &lt;C&gt;"));
}
