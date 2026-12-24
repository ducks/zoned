# Event reference · history schema 1

Each TOML file contains an events array. Every entry needs id, year and an action table with a type. Optional priority is a signed 32-bit integer defaulting to zero. Lower numbers run first. Optional description carries historical notes. Event IDs are unique throughout the schedule and use the same lowercase ASCII syntax as authored entity IDs. The namespaces are separate. Use explicit priorities for dependencies.

~~~toml
[[events]]
id = "plat"
year = 1890
priority = -10
[events.action]
type = "district.establish"
district = { id="core", name="Centre", min=[0,0], max=[100,100], columns=1, rows=1, zoning="mixed-use" }

[[events]]
id = "build"
year = 1890
[events.action]
type = "building.construct"
id = "hall"
parcel = "core:block:0:0:lot:0:0"
profile = { name="Market Hall", use="commercial" }

[[events]]
id = "open"
year = 1890
priority = 1
[events.action]
type = "business.open"
id = "grocer"
name = "Town Market"
building = "hall"
services = ["grocery"]
~~~

Use this with an empty genesis covering the rectangle. Inline action tables and [events.action] are equivalent. Question marks below mark optional fields. Nested district, street, plaza and policy tables follow docs/configuration.md, including meter units and the policy version. A bare reference is an ID.

| Action type | Fields in the action table | Effect |
| --- | --- | --- |
| milestone | title, entity? | Record a note, optionally about a known entity. No physical write |
| district.establish | district table, homes? | Generate streets, blocks and lots. Set homes=true for seeded housing on free lots. Default false |
| district.rezone | district, zoning | Change future use rules without evictions |
| building.construct | id, parcel, profile with name and use | Build on a vacant unreserved grid lot, inset 2 m, door at frontage midpoint |
| building.change_use | building, use | Change use, including conversion of a generated home |
| building.demolish | building | Require vacancy and release the parcel |
| entity.rename | entity, name | Rename a building, district, street, plaza or business with stable ID |
| business.open | id, name, building, services?, address? | Begin occupancy. Default services is empty |
| business.relocate | business, building, address? | Move the entrance and occupant. Omitted address clears old text |
| business.close | business | End occupancy. The building remains |
| street.construct | street table | Add an authored street or railway |
| street.modify | street table | Replace an authored segment with the same ID, specifying full geometry |
| street.remove | street | Remove an authored segment after resolving dependencies |
| plaza.establish | plaza table | Reserve a public disk |
| plaza.remove | plaza | Release the reservation |
| policy.enact | policy table | Activate a maximum_walk_time rule |
| policy.update | policy table | Replace an active rule under the same ID |
| policy.repeal | policy | End an active rule |

## Structural rules

District zoning is optional. Residential excludes new commercial and industrial uses. Commercial excludes industrial. Industrial excludes residential. Mixed-use and unset allow all modeled uses. Use values are residential, commercial, industrial, civic and transportation. Zoning spellings are residential, commercial, industrial and mixed-use. These are prototype rules. They apply on construction and use changes. Rezonings preserve existing nonconforming uses. Industrial districts cannot generate new homes. Parcel-specific overrides are outside this version.

Blocks and lots use the stable generated keys in docs/architecture/determinism.md. Read actual keys with inspect --year. One building fits each unreserved lot. Multiple businesses may occupy a nonresidential building. They share its frontage point for routing. Only residential buildings contribute walking origins. Close or relocate all occupants before demolition or conversion to residential use. Buildings and businesses have distinct identities. Retired IDs, including repealed policies, cannot be reused.

An authored corridor or plaza changes lot reservations and fails if it would reserve a developed lot. Removing a reservation leaves the lot empty until an explicit construction. Generated grid frontages support the subdivision and cannot be individually removed or reshaped. Rename works. An authored entrance must remain on its walking street. Grade separation and intersection precision follow docs/accessibility.md.

## What the journal records

Each applied record includes schema, one-based sequence, ID, source file, year, priority, kind, description, summary, scheduled definition hash, sorted affected IDs and typed changes keyed by entity or policy ID. Creates and replacements contain full resolved values in model units. Removes and repeals carry the key. A generated district records all actual lots and footprints. Replay applies these values directly. It never reselects land or invokes the grid generator.

Affected relationships include business entrances and previous and new buildings, building parcels, and generated parent links. History follows these direct links, without inferring distant causal relationships. To identify indirect impacts on travel, compare measured access across two dates.
