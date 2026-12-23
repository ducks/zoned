# A compiler for local spatial models

The zoned package has a library and a thin command adapter. There are no runtime downloads. The validated config is opaque to prevent accidentally passing meters to millimeter algorithms.

1. config decodes strict TOML, checks schema version, IDs, bounds, references, declared crossings and resource limits. It normalizes units and ordering. TOML diagnostics carry source positions. Semantic errors identify entities or fields.
2. generate collects authored reservations and builds the grid in generation. Blocks reference districts. Lots reference blocks. Generated footprints reference their lots. A building is a separate residential origin even if an establishment is nearby.
3. network splits walkable centerlines. Intersections are shared (point, level) keys. An edge names its parent street. A path can be represented by a pedestrian street. A railway is spatial context only.
4. compile returns a City with topology and policy inputs. policy evaluates rules without mutating the city. snapshot combines both. artifacts computes one report set, serializes it twice for standalone and self-contained use, draws SVG and hashes the three payloads.
5. planning compares stable identities and policy measurements. The CLI handles projects and exit codes. Local state transitions live in the planning adapter so other clients can use them.

## Library

From a workspace client use a path dependency on crates/zoned.

~~~rust
let input = zoned::parse(&std::fs::read_to_string("Zoned.toml")?)?;
let city = zoned::compile(input)?;
for result in zoned::policy::evaluate(&city) {
    println!("{}", result.explanation);
}
let files = zoned::artifacts(&city);
~~~

Use snapshot for the complete local interchange. Serializing City alone omits evaluated results. Low-level algorithms assume inputs satisfying the compiler bounds.

## Extension points

A neighborhood can later group districts or overlap administrative boundaries. Add address records separately from businesses and allow multiple establishments per building through occupancy records. Today a business has a stable ID, address text and street entrance. Services are shared identifiers. A move changes that entrance while retaining identity. Keep future mixed uses independent from building geometry.

Transit stops can become mode transfer nodes with separate route and schedule records. Waterways and green spaces need polygon reservations, pedestrian access points and explicit crossing rules. Add a georeferencing adapter at export. Keep each map theme downstream of compilation. Source composition and a Nix frontend can target the same normalized input once examples require them.

See architecture/determinism.md and decisions/ for invariants and storage.
