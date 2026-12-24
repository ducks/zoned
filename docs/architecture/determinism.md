# Reproducibility contract · algorithm 1

For a normalized schema 1 configuration including seed, fixed compiler and rule versions, Cargo.lock, assets and target environment, canonical artifact bytes must repeat. Build has no time or path fields. Files are named explicitly. Hashes cover exact UTF-8 payloads including final LF. The manifest excludes itself.

- **Reproducibility** uses sorted semantic IDs, sorted service lists, ordered maps and sets. Point ordering is X then Y. Earliest matching reservation wins by ID. Routing ties use distance then node. Invalid TOML fails at the parser. Semantic checks visit categories in fixed order and validated entries in ID order. Source locations naturally depend on input spelling.
- **Locality** uses a separate BLAKE3 digest of the UTF-8 string grid-v1/SEED/HOME_ID per footprint with decimal seed. The first three bytes supply independent parameters. Adding a distant district cannot consume another stream. Nearby reservations can remove homes. Connections can change citywide measurements.
- **Identity** uses authored global IDs and reserved colon-separated generated IDs. A grid cell keeps its district and zero-based column and row. Lot column and row and a home suffix complete its descendants. A seed change keeps IDs. Resizing a district can move the same indexed cell. Renaming its ID replaces the subtree.
- **Idempotence** means rebuilding leaves source and accepted state untouched and a semantic diff against the same model is empty. Reusing a superseded plan token fails.

## Numerical boundary

Inputs are bounded before scaling. Model coordinates fit ±100,000,000 mm. A difference is at most 200,000,000 mm. Squared lengths and the expanded lot separation tests fit i64 with margin. Segment intersections use i128 determinants and numerators (below 2 × 10²⁵). Non-integral millimeter intersections stop compilation. Grid divisions floor nonnegative offsets. A split edge rounds its length to the nearest millimeter using integer square root. Re-splitting a diagonal can change the summed rounded distance slightly. With 1024 straight lines, simple paths are bounded by total line length plus rounding. Policy comparison uses integer distance and speed.

Floating point is limited to presentation, including coverage after integer truncation and SVG coordinates and angles. SVG text names fonts without embedding them. Pixel output depends on fonts and viewer.

## Canonical form and scope

Pretty serde_json under Cargo.lock, two-space indentation, field order defined by serializers, BTreeMap key order and one trailing LF. Arrays follow normalized or traversal order. This is a project encoding, not a general JSON canonicalization standard. Changes to generation, tie handling or numeric rules require an algorithm bump and fixture review. Compiler version goes into the manifest.

Tests in compiler.rs, placeville.rs and cli.rs cover seed effects, locality, ordering, repeated generation, independent paths, snapshots and semantic idempotence. Verified on x86_64 Linux. Other operating systems and architectures remain unverified.

## Annual history schema 1

The temporal compatibility boundary is the pair of history schema and spatial algorithm. Bump the history schema before changing event semantics or canonical encoding incompatibly. The persisted normalized initial input hash excludes the simulation table. The manifest checks effective seed and start separately. A schedule fingerprint includes source-relative path, event ID, year, priority, notes and typed action after sorting service names. No absolute paths or clock readings enter this encoding.

The state fingerprint is BLAKE3 of compact serde_json for (history schema, year, City). A milestone alone does not change the physical city. Time still changes its fingerprint. The log prefix starts with the genesis object hash and chains BLAKE3 of (previous hexadecimal hash, applied record). Snapshot frequency affects neither fingerprint nor event order. Snapshot identity includes the prefix, sequence, schema, year and genesis.

Generated housing in district events uses grid-v1 with the effective simulation seed. Event order never consumes a shared random stream. There is no other random decision in this catalog. For future independent systems derive a separate BLAKE3 digest per draw from compact JSON of ("simulation-draw-v1", seed, year, system ID, entity ID, event ID, purpose, counter). Record the resolved outcome. A new algorithm requires new versioning and reproducibility tests. Replay must never draw again.

## Life v1

Compact serde_json serialization of the tuple (1, population seed, city ID, subject ID, year, purpose) is hashed with BLAKE3. Interpret the first eight bytes as little-endian u64. Sample via integer remainder, accepting the slight modulo bias. Tests pin the employment draw for seed 7, landing, one, 2000 to 5305079839347379889. Separate names, age, participation, preferences, demographic trials and queues use distinct purpose strings. A changed cohort size preserves earlier candidates' sampled attributes. Resource competition and household size can change assignments and later births. Yearly patches contain the actual outcomes. Replay performs no draws.

Life uses ordered collections, normalized biography, order and policy lists, one-based dwelling slots, integer seconds and integer minor units. A model change requires a new MODEL, new vectors and explicit archive compatibility handling. Debug and release have been compared on x86_64 Linux only.
