# Prior art · 23 December 2026

## Authoring and geometry

CityEngine CGA applies shape rules hierarchically. Borrow named rules and parentage, defer an interpreter. The open source MapGenerator uses tensor fields for roads, while Procedural Cities uses priority-driven road growth. Both suggest separating street proposals from land subdivision. Start with grids whose frontage can be proved. Vanegas et al. examine recursive subdivision and example-based parcels. Adopt explicit access to the street before attempting irregular lots.

- https://doc.arcgis.com/en/cityengine/latest/get-started/get-started-rule-based-modeling.htm
- https://github.com/ProbableTrain/MapGenerator
- https://github.com/lanmower/Procedural-Cities
- https://www.cs.purdue.edu/cgvlab/papers/aliaga/eg2012.pdf

## Interchange

OSM nodes, ways and relations separate shared vertices from tags. Overture connectors explicitly join segments. Keep semantic streets independent of split edges. Simple Features provides geometry vocabulary and PostGIS topology separates nodes, edges and faces. Neither requires embedding a database here.

- https://wiki.openstreetmap.org/wiki/Elements
- https://docs.overturemaps.org/guides/transportation/segments-and-connectors/
- https://www.ogc.org/standards/sfa/
- https://postgis.net/docs/Topology.html

RFC 7946 §4 requires geographic longitude and latitude. Defer GeoJSON until a real transformation exists. GeoPackage offers portable SQLite layers for GIS users. CityJSON indexed vertices and transforms suit later 3D solids. Keep the first interchange inspectable and local.

- https://www.rfc-editor.org/rfc/rfc7946#section-4
- https://www.geopackage.org/
- https://www.cityjson.org/specs/

## Access

OSMnx supports mode-specific graphs and weighted routing. Urban Network Analysis measures reach over network radii including building locations. Use shortest distance to any provider and report disconnected buildings separately. This misses variety, capacity and crossing delay. MATSim agent plans and SUMO microscopic networks require demand and operational inputs beyond a static reachability test.

- https://osmnx.readthedocs.io/en/stable/user-reference.html
- https://cityform.mit.edu/projects/urban-network-analysis
- https://matsim.org/
- https://eclipse.dev/sumo/docs/Networks/Import/MATsim.html

## Dependency review

Checked non-yanked releases via https://index.crates.io/ and API documentation. Publication recency is a maintenance signal, no guarantee. Direct choices had 2026 releases. Cargo.lock records the resolution.

- Derive strict schemas with https://docs.rs/serde and decode with https://docs.rs/toml (from_str). https://docs.rs/serde_json handles ordered structs. https://docs.rs/clap provides Parser, https://docs.rs/thiserror typed errors. Defer https://docs.rs/tracing until runtime observability needs more than reports.
- Use https://docs.rs/blake3 hash for content and keyed-by-identity sampling. A single draw per footprint avoids maintaining a https://docs.rs/rand_chacha stream. https://docs.rs/proptest and https://docs.rs/roxmltree check invariants and XML. Plain checked files and a timed standard-library harness suffice before adopting https://docs.rs/insta or https://docs.rs/criterion for approvals and statistical comparisons.
- https://docs.rs/geo and https://docs.rs/geo-types offer general predicates and shapes. Keep exact bounded segment predicates here to expose precision failures. https://docs.rs/geojson awaits georeferencing. https://docs.rs/rstar could prune candidate pairs. https://docs.rs/spade offers Delaunay triangulation for organic layouts. https://docs.rs/geos and https://docs.rs/proj add native deployment costs justified later by overlay and projection needs. All had 2026 releases.
- https://docs.rs/petgraph 0.8.3 (September 2025) offers single-source Dijkstra. A sorted adjacency map and standard heap make multiple sources and tie order explicit with little code.
