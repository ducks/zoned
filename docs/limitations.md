# Scope of the prototype

- Only rectangular disjoint grid districts with one lot scheme generate homes. An authored street alone generates no lots. Reservations apply across levels. Reserved lots can include road or public land and cannot be developed. No manual building or polygon input.
- Streets are single segments. Use distinct IDs for adjoining pieces. Same-level collinear overlap on walking streets and nonrepresentable crossings fail. Generated conflicts surface at build. No ramps, transfers or pedestrian barriers beyond disconnected topology.
- Service entrances must lie exactly on authored walkable lines. A point is a modeled entrance, with no storefront footprint. Every generated building counts equally. A project can improve a percentage by removing poorly served buildings. Review counts and IDs.
- No automatic label collision avoidance or pagination. Very long names, dense entrances, extreme scales and coincident labels can crowd the sheet. Street strokes and symbols are cartographic. No real-world georeference.
- Input is one trusted local TOML file. Use a different checkout for concurrent project edits. Build writes disposable files individually. Check manifest hashes before consuming a copied set. Only apply provides atomic state replacement. Diff reads same-algorithm local snapshots and does not certify foreign JSON.
- No signing, remote state, schema migration or automatic backup pruning. License choice remains open.
