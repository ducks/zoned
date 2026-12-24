# 02 · Life — An Inconvenience Called People

## Baseline and constraints

Started on feature/02-life at aa2951c with a clean tree and three local commits beyond origin/main. The single Rust package has a strict normalized input, ordered City entity map, annual resolved journal, hash-checked checkpoints, an atomic local manifest, independent plan acceptance and a fixed-frame SVG atlas. Keep those boundaries. No new service, dependency or clock.

Baseline make check examples placeville-history bench-simulation passed 33 tests. The static build occupied 975519 bytes, the archive 1752023 and atlas 2330402 (du -sb). Release median in-memory history was 21.68 ms. The original 86-event replay fingerprint was 6bcce82c5c95cd28be17bd3d0fcef62a3648f405f0fce813399e70ea1487a425. In 1897 there are 12 residential cottages, in 2026 there are 303 residential buildings.

## Sequence and architecture

1. Add an optional versioned population to City. Define authored and generated identities and integer counter sampling with golden vectors.
2. Resolve annual demographic changes, scarce units, job slots and walking destinations after structural events. Store only changed records and significant causes. Replay patches without generation.
3. Verify accounting and references. Expose end-of-year reports, recurring intentions, policies, inspection, causal history, planning and comparisons.
4. Keep the original fixtures intact. Add an inhabited Placeville using the same chronology, a tiny competition case, independent scenario builds and offline atlas layers.
5. Measure 100, 1000 and 10000 residents, archive and atlas costs. Verify clean builds, resume, snapshots, release equivalence, Nix and Docker.

## Acceptance and risks

Require unchanged disabled artifacts and prior history, annual conservation, bounded assignments, no retrospective knowledge, stable replay, enforceable policy failures and six reproducible experiments including an inspectable life. Main risks are repeated routing, growing histories and coupling generated attributes to scarce allocations. Share shortest-path trees by provider, use ordered IDs, bound traces and benchmark before optimization. Defer markets, government, branching, autonomous construction, continuous transport and predictive demographic models.

## Implementation record

The five planned stages are implemented in the existing crate. No new dependencies. The census is opt-in, with stable Id keys and typed composite relationships. Annual time remains the only authoritative date. Weekly intervals are derived. Model 1 stores changed people and households plus the active capacity frame in the existing content-addressed archive. A source preview uses the configured end year. No simulation write occurs in plan or apply. See docs/decisions/005-life.md and docs/population.md.

The populated example shares the unchanged history inputs via a relative symlink. Twelve cottages open in 1897. Twenty residents form the first census. There are 556 residents, 1190 historical citizens, 208 households and 131 employed people in 2026. The 2026 balance is 552 + 7 births + 4 arrivals − 5 deaths − 2 departures. Fourteen households lack accommodation. Four independently simulated municipal interventions, one recorded lifetime and a two-person capacity contest run via make scenarios. See examples/placeville-life/README.md.

The atlas uses sparse changes, two themes and 31 survey dates. The base history keeps its 29 survey dates. The new atlas template changes disposable HTML and adds light sheets for both projects. The original municipal archive retains its baseline fingerprint. No external resources are required at runtime.

## Verification

- Direct 1890–2026 versus 1890–1950–1975–2026 in separate temporary projects. Compared full project directories including timeline, census CSV, 1975 snapshot, citizen history, build, event objects and checkpoints. Compared a debug rebuild with release bytes. Verified the journal from genesis independently of checkpoints.
- Verified fingerprint 146fbab7edde586e5ee37f0dd23bcdd8a246845efa8a0ae66c5b1696411fc49f for 216 records including 130 population years and 14 checkpoints. No guarantee yet across CPU architectures.
- Chromium local-file checks exercised dark and light views, exclusion before arrival, search, year navigation, layer switching, route display and workplace occupancy. Used a temporary script harness in the generated atlas, then removed it. Checked the static example in docs/population.md and the Placeville walkthrough. Benchmarks and sizes are recorded in docs/performance.md.

## Remaining boundaries

Year-only birthdays, walking only, fixed activities, no income accounting or affordability tests, no returns after departure. Explicit joins can split and merge households. No autonomous household splitting. Employment has one slot type per establishment. Limited access and strict travel assumptions can leave needs unmet. Simultaneous causes are associated at annual resolution. The atlas is sampled and the CLI is authoritative for intermediate dates. Future biography edits currently require an explicit rebuild. Archive size and route-tree memory should be measured before extending the workloads. Commerce and later milestones are deferred.

## Final local checks

Both make check and cargo test --workspace --all-features passed 47 tests, including 14 new population tests. cargo fmt --all -- --check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo build --workspace and make examples docs placeville-history placeville-life scenarios succeeded. The invalid fixture was rejected for its missing street. A separate offline build of aa2951c produced byte-identical city.json, map.svg, report.json and manifest.json for minimal, connected, neighborhoods, placeville and placeville-history.

Nix flake check and package build passed on x86_64 Linux with nix-command and flakes enabled. Verified replay using the Nix binary and the multi-stage Docker image with networking disabled. Nix omitted the other architectures. CI was updated locally. No remote workflow was triggered.
