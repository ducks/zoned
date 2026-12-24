# Annual simulation

Zoned can compile a design without giving it a date. To give it a past, add the following table to Zoned.toml and author the listed files using docs/events.md.

~~~toml
[simulation]
start_year = 1890
end_year = 2026
tick = "year"
seed = 42
snapshot_interval = 10
event_files = ["history/founding.toml", "history/modern.toml"]
~~~

Only start_year is required. Years range from 1 to 9999. The optional upper bound must include the start. Without an end, choose --until YEAR or --years N. Only year ticks are accepted. Omit seed to inherit city.seed. The city seed governs genesis. The effective simulation seed governs subsequent grid development. Snapshot intervals are positive u16 values, default 10. The first snapshot is taken **after** the start year, then every interval relative to that year. Changing the interval affects future checkpoints only.

Files default to an empty list. Supply explicit project-relative paths with forward slashes, without dot components. Paths identify event sources and affect recorded provenance. The loader sorts paths, reads each as UTF-8 and orders the merged schedule by year, ascending signed priority, then ASCII ID. No directory discovery. check validates settings, references to files, event shapes, IDs and time ranges. Use simulate --dry-run to check actual transitions and relationships through a target year.

## Clock and commits

Genesis is the compiled city immediately before the start year. The clock has no completed year yet. One tick applies all events for the next year in order. A later event in that year observes earlier changes. There is no hidden dependency sort. A query for 1950 means **after every 1950 event**. Construction in 1902 and demolition in 1987 give active end-of-year states in [1902, 1987). Creation and removal within one year both appear in the log.

--years 1 completes the start year on a fresh project. On resume it processes the next year. Empty years advance the clock without inventing events. Advancing to the committed year checks compatibility and makes no changes. Use inspect --year for the past. To revise the past, review simulate --rebuild --dry-run and deliberately repeat without --dry-run. A rebuild replaces the active historical timeline from genesis through the requested end. It can shorten history.

A library advance stages each eventful year against a copy of the live city. It checks intermediate infrastructure dependencies, validates footprints, refreshes connectivity and evaluates active policies on changed years. Empty years retain their state. A failed year leaves earlier completed years in the library instance. The filesystem adapter publishes the **entire invocation** together. If a late year fails, even earlier years from that invocation remain unpublished. Correct the event and rerun. No partial log is visible.

Policy failures are measurements. Neither warning nor error severity prevents recording history. Reports include the start year, previous committed year, inclusive end, annual and event counts, counts by kind, entity and policy operations, checkpoint years, findings on eventful years, full final policy reports and the end-state fingerprint. Counts of operations include generated entities and repeated edits. The no-write dry run returns the same report for the same starting point.

## Storage and recovery

The project owns a separate .zoned/simulation/ directory.

| File | Contract |
| --- | --- |
| manifest.json | Checksummed schema and algorithm, city, normalized genesis input hash, effective seed, tick, start, current year, interval, ordered object references, sequence and final fingerprint |
| genesis-HASH.json | Immutable compiled City, including normalized millimeter geometry, relationships and graph |
| events-HASH.json | Immutable typed array for one nonempty year in sequence order |
| snapshot-HASH.json | Optional complete City with schema, year, genesis identity, last sequence, chained history prefix and fingerprint |
| writer.lock and .pending | Advisory local file lock and scratch file. Neither supplies historical data |

Objects are named by BLAKE3 of their compact JSON bytes. A writer locks before reading, writes and syncs each new object, then atomically renames a synced manifest within the same directory. Unix builds sync the directory before and after publication. A competing writer fails. Readers pin one manifest. Stale scratch data, unreferenced batches and old objects from rebuilds are ignored. They are retained without automatic garbage collection. Keep a backup of the directory before replacing a history you may want later. This assumes a trusted local project and filesystem with working locks and atomic rename.

Archive opening verifies the manifest, genesis, every committed log checksum, schema, boundary, event uniqueness, order and sequence. A damaged committed batch fails even if a later snapshot is intact. A historical query checks the newest eligible snapshot and falls back with a diagnostic to an earlier one or genesis if needed. Replay verification ignores all snapshots and compares independent reconstruction with the final fingerprint. Restore a damaged authoritative archive from backup or explicitly rebuild from reviewed sources. Checksums detect accidental damage and provide no authentication.

## Drift and desired state

On resume, normalized initial inputs, start, effective seed and the entire schedule through the last completed year must match. Comments, whitespace, unordered declarations and sorted service sets are immaterial. Moving an event between files, editing its notes, deleting a past event or inserting one in a previously empty year changes history. The end bound can change if it still covers committed time and all scheduled events. Future additions and edits are allowed. Read-only queries require no current source files.

For projects without population, build, inspect without a year, validate, plan and apply still concern the declarative design. plan and apply use .zoned/state.json. They never reconcile a simulated world or replace its log. Simulation starts from the compiled definition, never from accepted state. A demolished genesis building stays absent. Changing desired geometry requires an explicit rebuild before advancing that history.

## Embedding

~~~rust
use zoned::simulation::{Simulation, Year, load_schedule};
let config = zoned::parse(&std::fs::read_to_string(root.join("Zoned.toml"))?)?;
let events = load_schedule(root, &config)?;
let mut sim = Simulation::new(config, events)?;
let report = sim.advance_to(Year::try_from(2026)?)?;
let earlier = sim.state_at(Year::try_from(1950)?)?;
~~~

Simulation::initialize also takes a compiled City, Settings and typed Scheduled values from a caller. Use simulate(root, Run) for durable advancement and Archive::open for queries. Archive::series streams frames in one pass. The in-memory engine needs no files and reconstructs from its log. The durable adapter supplies checkpoint storage. Keep future system proposals upstream of resolution and persist all choices before replay.

## Life v1

The initial definition fingerprint includes the normalized population specification when present. Changes to it, including future biography edits, require deliberate simulate --rebuild. Future municipal schedule entries can still change independently. A committed census never rereads that definition. A bad snapshot can be skipped, a bad journal cannot. A model mismatch requires rebuilding with a compatible binary or restoring a compatible archive. Keep the original archive if you need the old history. Unreferenced content-addressed objects may remain on disk after a rebuild.

Within schema 1 the optional population field in City and Applied adds Life model 1. Existing disabled projects omit it. Use current binaries for populated archives. build writes population-report.json beside city.json. The report can be derived from the active state. There is no second mutable household file. The plan token binds accepted bytes and the source preview, population inputs, simulation settings, schedule and existing manifest when planning with a temporal population. apply rechecks under cooperating locks, honors blocking findings and leaves the simulation untouched. See docs/population.md for annual ordering.
