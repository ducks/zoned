# A compiler for local spatial models

The zoned package has a library and a thin command adapter. There are no runtime downloads. The validated config is opaque to prevent accidentally passing meters to millimeter algorithms.

1. config decodes strict TOML, checks schema version, IDs, bounds, references, declared crossings and resource limits. It normalizes units and ordering. TOML diagnostics carry source positions. Semantic errors identify entities or fields.
2. generate collects authored reservations and builds the grid in generation. Blocks reference districts. Lots reference blocks. Generated footprints reference their lots. Each residential building is a distinct walking origin.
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

A neighborhood can later group districts or overlap administrative boundaries. Add first-class address records independently of establishments. Temporal occupancy already permits multiple establishments per nonresidential building. Today a business has a stable ID, address text and street entrance. Services are shared identifiers. A move changes that entrance while retaining identity. Keep future mixed uses independent from building geometry.

Transit stops can become mode transfer nodes with separate route and schedule records. Waterways and green spaces need polygon reservations, pedestrian access points and explicit crossing rules. Add a georeferencing adapter at export. Keep each map theme downstream of compilation. Source composition and a Nix frontend can target the same normalized input once examples require them.

See architecture/determinism.md and decisions/ for invariants and storage.

## Time and history

The simulation module adds an optional path through the same compiler. simulation/mod.rs defines the calendar, schedule, typed actions, errors and ingestion. transition.rs resolves actions against the live City, validates relationships and produces typed writes. engine.rs stages a year, updates routing and evaluates policies. storage.rs owns local publication and verification. query.rs provides statistics, lifecycles and endpoint comparisons. temporal.rs adapts CLI options without parsing source files for historical reads.

City remains the only spatial registry. Buildings may carry a profile, businesses may reference buildings and districts may carry zoning. Optional fields are omitted when unused, preserving the original survey bytes. A city at a given date goes through the same network, policy, planning and render modules. Undated designs remain supported.

## Life

population/mod.rs defines biographies, resource relationships, choice summaries and versioned patches. tick.rs processes demographics, records transitions and stages sparse writes. allocation.rs shares provider trees for the annual round. report.rs checks invariants and evaluates population limits. query.rs derives representative schedules, histories, occupancy and endpoint impacts. The life.rs binary adapter presents them. See docs/decisions/005-life.md for the contract.

Use compile for a static census. With a schedule, pass parsed configuration and events to Simulation::new and read simulation.city().population after advance_to. Call State::stats, State::week, State::occupancy, population::history, population::impact and population::verify directly. Use planning::preview for filesystem-backed design proposals. The low-level Simulation::initialize has no population configuration argument. Use Simulation::new to enable annual generation.
