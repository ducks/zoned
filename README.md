# Zoned
**Terraform for the meatspace.** Deterministic cities. Nondeterministic people.

~~~sh
nix develop
make check
make placeville
~~~

![Placeville municipal survey showing the railway, General Purpose Circle and six establishments](examples/placeville/map.svg)

Open examples/placeville/.zoned/build/map.svg. The first survey has 518 residential buildings. All have a walking route to Circle Market. Six miss the ten-minute target. The council has requested a second opinion.

The reference project lives in examples/placeville. Its README walks through moving the grocery and comparing results. A light sheet is in examples/placeville/map-light.svg.

## Run locally

Use a flake-enabled Nix installation. With features disabled, run `nix --extra-experimental-features 'nix-command flakes' develop`. Alternatively install rustup and GNU Make. rust-toolchain.toml pins the stable release. Dependencies are fetched at build time. The compiler works offline.

~~~sh
make build
target/debug/zoned init my-town
target/debug/zoned -C my-town check
target/debug/zoned -C my-town build
target/debug/zoned -C examples/placeville inspect street railroad
target/debug/zoned -C examples/connected validate --json
target/debug/zoned -C examples/placeville render --format svg --theme light
~~~

The current directory is the default project. -C also resolves relative init and diff paths. init creates a new directory from Ford. Edit Zoned.toml to name the town. Use --json for scripted output. Usage errors follow clap conventions. Exit 0 means command success, 1 means invalid input, I/O error or stale plan, 2 means argument error and 3 means a blocking policy result from validate or apply.

| Command | Effect |
| --- | --- |
| check | Check schema and authored semantics without generating land |
| build | Write city.json, map.svg, report.json and manifest.json under .zoned/build, even with policy violations |
| validate | Evaluate policies and return their enforcement result |
| render --theme dark or light | Write a separate map-dark.svg or map-light.svg |
| inspect KIND ID | Print one entity including parent links |
| plan --json | Compare source against .zoned/state.json or an empty baseline and issue a review token |
| apply --plan TOKEN | Recheck and accept a passing plan locally, retaining prior state |
| diff before.json after.json | Compare two city snapshots |
| version | Print compiler version |

Run make help for all targets. nix build produces result/bin/zoned. make dist creates a local host archive. Build a container with `docker build -t zoned:local .` and run `docker run --rm --network none -v "$PWD/examples/placeville:/project:ro" zoned:local check`. For writes use a writable mount and --user matching its owner.

## How it works

Zoned is a headless Rust library and CLI. It compiles TOML into a bounded local model, subdivides rectangular grids, reserves land, splits walking links by level and measures shortest routes. One generated home contributes one origin. No resident behavior is inferred. The model cannot establish social optimality, economic feasibility, sustainability or regulatory compliance.

Start with docs/configuration.md, docs/architecture.md and docs/architecture/determinism.md. See docs/generation.md, docs/accessibility.md, docs/policies.md and docs/limitations.md for assumptions. Local state recovery is in docs/decisions/002-state.md. docs/roadmap.md tracks future work.

## Contributing

Add new rules with threshold tests in policy, generation algorithms with locality tests in generation, and rendering themes with inspected sheets in render. Add municipalities under examples with provisional geography clearly marked. See CONTRIBUTING.md. License selection is outstanding. This prototype is unpublished and no open-source license has yet been granted.
