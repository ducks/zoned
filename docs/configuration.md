# Schema 1
See examples/minimal/Zoned.toml. Unknown keys fail. Use globally unique ASCII IDs matching [a-z0-9-]+ and nonblank printable names. Arrays of tables default to empty. See coordinate-systems.md for units.

- schema_version must equal 1.
- city requires id, name and nonnegative integer seed.
- boundary requires min and max pairs ordered southwest to northeast.
- Each streets entry requires id, name and distinct from and to pairs. kind defaults to pedestrian. transit_boulevard and railway are also accepted. level defaults to 0 and is a signed 16-bit grade identifier.
- Each plazas entry requires id, name, center pair and positive radius in meters. The disk must fit inside the boundary.
- Each districts entry requires id, name, min and max pairs and integer columns and rows (1–64 each). Leave a gap between districts. Cells need at least 42 m width and 32 m height. Total limits are 4096 cells and 1024 street segments before splitting.
- Optional top-level walking_mm_s is a speed in millimeters per second (1–10000, default 1300). Put it before any table.
- Each businesses entry requires id, name, street (authored walkable street ID) and at (entrance point on that segment). Optional address is a display string. services is an optional array of distinct IDs. The same service can occur at several businesses.
- Each policies entry requires id, version = 1, kind = "maximum_walk_time", destination (service ID) and minutes (1–65535). severity defaults to "error" and also accepts "warning". A service without providers is meaningful.

Optional district zoning accepts residential, commercial, industrial or mixed-use. A static grid still generates its initial homes. Subsequent development follows docs/events.md. Static business tables use a named street. Building occupancy uses business.open in a schedule.

See docs/simulation.md for the optional simulation table, time ranges and relative file resolution. All dates must be explicit. No simulation table means the project has no historical clock.

## Optional synthetic census

Use [population] with reference_year and optional initial_residents. Omit the table to disable. Settings, biographies, household orders, jobs, limits and the full worked example are in docs/population.md. check validates syntax and configured ranges. Occupancy and eligibility errors need the actual city, so use build or simulate --dry-run as well.
