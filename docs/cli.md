# Zoned CLI

## Ask the municipal archive

Run make placeville-history from the repository root before these queries. This example covers municipal history. For resident queries, run make placeville-life and use examples/placeville-life instead.

~~~sh
z=target/debug/zoned
p=examples/placeville-history
"$z" -C "$p" history mainline-station
"$z" -C "$p" inspect building mainline-station --year 1930
"$z" -C "$p" timeline --from 1970 --to 1989
"$z" -C "$p" history warehouse
"$z" -C "$p" render --year 1890
"$z" -C "$p" render --year 2026
"$z" -C "$p" diff --from 1950 --to 2026
"$z" -C "$p" analyze --from 1890 --to 2026 --step 10 --csv
"$z" -C "$p" replay --verify
~~~

The warehouse was built in 1914, lost its freight tenant in 1971 and was demolished in 1979. Its history remains available after it disappears from the map. The dated sheets go to `examples/placeville-history/.zoned/build/history/`.

A year means the state after all events in that year. Compare two dates with `diff` for net changes. Use `timeline` to find a shop that opened and closed between those dates.

### Start a history from scratch

The following example copies just the authored files into a temporary directory. It works even if the atlas has already advanced the original project to 2026.

~~~sh
z=target/debug/zoned
trial=$(mktemp -d)
cp examples/placeville-history/Zoned.toml "$trial/"
cp -R examples/placeville-history/history "$trial/"
"$z" -C "$trial" simulate --until 1950
"$z" -C "$trial" simulate --until 2026 --dry-run
"$z" -C "$trial" simulate --until 2026
"$z" -C "$trial" replay --verify
~~~

The first run commits 38 events. Resuming adds 48. A dry run evaluates the same transitions without writing files. Historical reads use the saved initial city and event log independently of current source edits.

See `docs/placeville-history.md` for the full walkthrough, `docs/events.md` for the event catalog, `docs/simulation.md` for persistence and recovery, and `docs/history.md` for query options.

## Create a town

~~~sh
make build
target/debug/zoned init my-town
target/debug/zoned -C my-town check
target/debug/zoned -C my-town build
target/debug/zoned -C my-town plan --json
~~~

Edit `my-town/Zoned.toml` to change the starter town, Ford. The default project is the current directory. Use `-C` to select another project and `--json` for structured output.

## Commands

| Command | Effect |
| --- | --- |
| `init DIRECTORY` | Create a new directory with a starter configuration |
| `check` | Check configuration and scheduled event definitions without generating land |
| `build` | Write city.json, map.svg, report.json and manifest.json under .zoned/build, even with policy violations |
| `validate` | Evaluate the design's policies and return their enforcement result |
| `plan --json` | Compare the design with accepted state and issue a review token |
| `apply --plan TOKEN` | Recheck and accept a passing plan locally, retaining prior state |
| `simulate --until YEAR` | Advance an opted-in project through the target year |
| `timeline` | List committed events, optionally filtered by year, type or entity |
| `history ID` | Show an entity's lifecycle and related events |
| `inspect KIND ID` | Inspect a design entity. Add --year YEAR for historical state |
| `render --theme light` | Render a separate SVG. Dark is the default. Add --year YEAR or a range for historical sheets |
| `analyze --year YEAR` | Measure historical buildings, businesses, streets and policy outcomes |
| `diff before.json after.json` | Compare two snapshots. Use --from YEAR --to YEAR instead for historical endpoints |
| `replay --verify` | Reconstruct the latest city from the initial state and log, then verify its fingerprint |
| population | Show census statistics, add citizens or households to list active records, or use --from and --to for a series |
| explain ID | Show a citizen's choices, scores and selection rules |
| routine ID | Expand weekly intentions, optionally with --day 1 through 7 |
| activity --day 1 --at 08:55 | Count scheduled activities and unknown locations |
| impact --event ID | Show annual changes. Use --json for linked records or --from and --to for an interval |
| `version` | Print the compiler version |

`plan` and `apply` manage the declarative design in `.zoned/state.json`. Only `simulate` advances history in `.zoned/simulation/`. Add a `[simulation]` table to opt in. Future events can change. Editing committed events requires an explicit rebuild.

Exit codes are 0 for success, 1 for input or execution errors, 2 for argument errors and 3 for blocking policy results from `validate` or `apply`. Historical policy failures remain recorded observations.

## Model and limits

Zoned subdivides rectangular grids, reserves land, splits walking links by level and calculates shortest paths from residential entrances. Spatial walking coverage counts buildings. An optional [population] section adds separate resident-weighted reports and policies. With both population and simulation enabled, build and plan preview the declared end year. A census from the archive can therefore be earlier than a proposed build. Seeded assumptions make fictional choices reproducible. They provide no evidence of predictive accuracy, economic viability or regulatory compliance.

Start with `docs/configuration.md`, `docs/architecture.md` and `docs/architecture/determinism.md`. See `docs/generation.md`, `docs/accessibility.md`, `docs/policies.md` and `docs/limitations.md` for assumptions. Local state recovery is in `docs/decisions/002-state.md`.

## Development

Run `make help` for all targets. Use `make test-simulation` for history tests and `make bench-simulation` for timings. `nix build` produces `result/bin/zoned`. `make dist` creates a local host archive.

~~~sh
docker build -t zoned:local .
docker run --rm --network none -v "$PWD/examples/placeville:/project:ro" zoned:local check
~~~

For writes use a writable mount and `--user` matching its owner.

Add policies with threshold tests, generators with locality tests, and renderers with inspected snapshots. New municipalities belong under `examples/`. See `CONTRIBUTING.md` and `docs/roadmap.md`.

## Commerce

Run `make placeville-commerce`, then try `target/release/zoned -C examples/placeville-commerce commerce --year 2026 --json`. Use `commerce --from 1897 --to 2026 --csv` for annual statements. Ranges skip pre-census years. Historical dates require committed history. Without a date or archive, Commerce previews source.

Inspect a household for wage contributors, preferred quote, actual purchase and unmet needs. Inspect a business for payroll, customers and grocery results. The commerce field of a population impact lists changes between endpoints for continuing households and stores. Closures are separate from loss transitions. A purchase event records a changed store, spend or outcome. Event associations can include same-year street edits.

See [Commerce model 1](milestones/03-commerce.md) for inputs, annual cents and reconciliation. The optional unaffordable_households limit appears with the population findings. Always read it alongside no_access in the Commerce report.
