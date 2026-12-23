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
