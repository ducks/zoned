# 002 · Review local transitions (accepted)

Commit TOML, examples, Cargo.lock and flake.lock. No external input assets require a project lock yet. Ignore .zoned. Build products are disposable. Only apply changes accepted state.

Run zoned plan --json to review ID lists, geometry edits, changed classifications or reservations, business changes, metadata and service access. Trends compare coverage first, then worst reachable seconds. Inspect policy changes before interpreting a trend. Changing the denominator or target can change a score without improving any individual trip.

Run zoned apply --plan TOKEN using the review token. The program serializes local writers, recompiles, verifies both revisions, saves old bytes by content hash and renames a synced temporary file on the same filesystem. The token is a freshness check, not a signature. Keep source edits separate from applying. No distributed locking or untrusted directories. For recovery stop writers, compare a state-HASH.json backup with state.json using zoned diff, then copy the chosen backup to a temporary file and rename it to state.json. Backups are retained until manually removed.
