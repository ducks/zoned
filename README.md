# Zoned

**Terraform for the meatspace.** Deterministic cities. Nondeterministic people.

Zoned is a Rust library and CLI for describing cities in TOML. Generate a street network, draw a map, measure walking access, and replay a city's history through the lives of synthetic residents. The compiler and historical atlas run offline.

## Try Placeville

With Nix and flakes enabled, run the following from a terminal.

~~~sh
git clone https://github.com/ducks/zoned.git
cd zoned
nix develop
make check
make placeville
make placeville-history
make placeville-life
~~~

If flakes are disabled, use `nix --extra-experimental-features 'nix-command flakes' develop`. Alternatively, install rustup and GNU Make and skip the Nix step. The first build needs access to dependencies.

| Open locally | What you'll see |
| --- | --- |
| `examples/placeville/.zoned/build/map.svg` | A municipal survey with parcels, homes, plazas, railways and named businesses |
| `examples/placeville/.zoned/build/report.json` | Walking distances to the nearest grocery and the six homes outside the ten-minute target |
| dist/life/index.html | An inhabited atlas with searchable residents, walking routes, housing, workplaces and two themes |
| `dist/history/index.html` | An offline atlas with 29 dated maps, a timeline slider, event summaries and building counts |

![Placeville municipal survey showing the railway, General Purpose Circle and six establishments](examples/placeville/map.svg)

**The two examples use different town plans.** The static design in `examples/placeville` has 518 homes. All have a route to Circle Market, and 512 are within ten minutes. Move the market and compare results using `examples/placeville/README.md`. A light map is in `examples/placeville/map-light.svg`.

The fictional chronology in `examples/placeville-history` starts with two buildings in 1890. By 2026 it has 315 buildings, including 303 homes, across ten districts. Its 86 recorded events span 137 years.

## Who lost a home in 2022?

The populated example shares the fictional chronology. Its first census takes place in 1897 when twelve cottages open. By 2026, 556 synthetic residents live in 208 households. Fourteen households cannot find a suitable unit despite 109 vacancies.

~~~sh
z=target/release/zoned
p=examples/placeville-life
"$z" -C "$p" population
"$z" -C "$p" inspect citizen margaret-holloway --year 1975
"$z" -C "$p" history margaret-holloway
"$z" -C "$p" impact --event reuse-home --json
"$z" -C "$p" population --from 1897 --to 2026 --csv
"$z" -C "$p" replay --verify
make scenarios
~~~

Search for Margaret in dist/life/index.html. In 1975 she walks to Mainline Coffee. In 2022 her household loses its home to a commercial conversion. Follow the evidence in examples/placeville-life/README.md, including six repeatable experiments. See docs/population.md to populate your own town.

## Ask the municipal archive

After the quickstart, run these commands from the repository root.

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

## License

This repository is public. An open-source license has yet to be selected.
