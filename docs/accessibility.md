# Getting there

Split bidirectional pedestrian and transit boulevard centerlines at exact same-level intersections, including T junctions. A different level passes through without a connection. Rail is excluded. Plaza disks reserve land and retain the underlying walking links. They add no shortcuts.

A business entrance splits its named authored street. Each home has a door facing a generated street. Add the perpendicular connector length to that frontage, then use multi-source Dijkstra from all matching service entrances. There is no nearest-street jump across a barrier. Edges carry nearest-mm Euclidean length. Travel ignores slope, waiting, capacity, opening hours and crossing restrictions.

Try examples/neighborhoods. The west side has no connection. Extend Pier Walk west by changing its start to [-240,0] and validate again.
