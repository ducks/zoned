# Schema 1
See examples/minimal/Zoned.toml. Unknown keys fail. Use globally unique ASCII IDs matching [a-z0-9-]+ and nonblank printable names. Arrays of tables default to empty. See coordinate-systems.md for units.

- schema_version must equal 1.
- city requires id, name and nonnegative integer seed.
- boundary requires min and max pairs ordered southwest to northeast.
- Each streets entry requires id, name and distinct from and to pairs. kind defaults to pedestrian. transit_boulevard and railway are also accepted. level defaults to 0 and is a signed 16-bit grade identifier.
- Each plazas entry requires id, name, center pair and positive radius in meters. The disk must fit inside the boundary.
