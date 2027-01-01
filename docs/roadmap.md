# Implementation plan and milestone record
Work in order. Each checkpoint requires a build, observable example or test, and documentation.

- [x] M0 Establish the workspace, research choices, check CI and package paths.
- [x] M1 Normalize typed TOML and compile authored geometry to local JSON and SVG.
- [x] M2 Generate independent rectangular districts and test land reservations.
- [x] M3 Split walking edges, evaluate services and verify positive and negative cases.
- [x] M4 Compare semantic IDs and safely accept a reviewed local proposal.
- [x] M5 Inspect Placeville in two themes, measure stages and reproduce the walkthrough.

## Temporal milestone 1 · complete

- [x] Persist genesis and ordered typed event outcomes. Verify drift, atomic recovery, resume and snapshot-independent replay.
- [x] Inspect lifecycles, compare dates, measure historical walking access and render consistent map series.
- [x] Exercise 1890–2026 Placeville, publish local atlas generation targets and measure stages.

The baseline passed 16 tests with no pre-existing failures. See docs/placeville-history.md for the reproducibility record and docs/performance.md for workloads.

## Milestone 02 · Life

- [x] Resolve authored and synthetic biographies, housing, employment, service choices, demographic changes and weekly intentions.
- [x] Verify annual population patches, reconstruct past lives and compare proposed or historical impacts.
- [x] Exercise the inhabited atlas, six reference scenarios and a 10000-citizen benchmark. See docs/milestones/02-life.md.
- [ ] Extend sensitivity testing and shared routing caches before introducing larger workloads.

## Milestone 03 · Commerce · complete

Can a household buy groceries at a store it can reach, and can that store cover its costs? See the [specification and worked example](milestones/03-commerce.md) and [decision 006](decisions/006-commerce.md).

- [x] C0 Measure the Life baseline, including many providers and sensitivity to walking limits and pay. Verify existing route sharing.
- [x] C1 Turn filled jobs into payroll and calculate household budgets.
- [x] C2 Resolve affordable grocery purchases and reconcile household spending with sales and operating results.
- [x] C3 Persist versioned annual accounts and verify historical reconstruction, resume and disabled compatibility.
- [x] C4 Expose statements, purchase explanations, impact reports, an affordability policy and offline atlas layers.
- [x] C5 Run independent price, wage, closure and street experiments in a separate Placeville example. Record performance and review artifacts.

The [Placeville walkthrough](../examples/placeville-commerce/README.md) traces a purchase from wages through a household budget to Depot Cooperative. All three statements reconcile after replay. See [benchmarks](performance.md) for the cost of adding providers. Before automatic closures, investigate funding and external demand.

The prospective sequence continues with 04 Government, 05 Alternatives, 06 Placeville and 07 Emergence. These remain separate investigations.

## Next investigations

- [ ] Test artifact hashes across OS and CPU targets. Add schema migration fixtures before v2.
- [ ] Add parcel-specific zoning, polygonal blocks, recursive subdivision and protected green corridors.
- [ ] Evaluate terrain-aware generation, waterways and floodplains, procedural street growth, Voronoi and organic settlement patterns.
- [ ] Model railway and tram routing, timed transit schedules and GTFS integration.
- [ ] Import OpenStreetMap with real projections, then export GeoPackage, RFC 7946 GeoJSON and CityJSON.
- [ ] Prototype interactive web maps, WebAssembly and 3D rendering.
- [ ] Evaluate configuration composition, Nix-based configuration, constraint solving and optimization.
- [ ] Research more detailed behavior, economic models, infrastructure capacity and interconnected municipalities.
- [ ] Explore public development proposals, Git-based municipal governance, public participation and collaborative worldbuilding.

## Verification record

| Milestone | Local verification | Boundary |
| --- | --- | --- |
| M0 | make check build and locked development shell | License pending |
| M1 | cargo run -- -C examples/minimal build and SVG inspection | Local coordinates only |
| M2 | cargo test --test compiler | Rectangular cells |
| M3 | cargo test --test routing and both Alder Bay validations | One walking mode |
| M4 | cargo test --test cli including stale acceptance and recovery | Local cooperating writers |
| M5 | Clean local clone, nix develop, make check placeville, nix build, make bench, make dist, both sheets inspected, Docker offline check | x86_64 Linux only |

For the next checkpoint, reproduce the Placeville manifest on another platform before extending the determinism claim. See performance.md for baseline timings and examples/placeville/README.md for the grocery experiment.
