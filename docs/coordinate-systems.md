# Coordinates
Use whole meters in TOML, east and north from (0, 0). Bounds are inclusive and limited to ±100 km per axis. The local JSON model uses integer millimeters for every point and dimension. Only SVG reverses Y. There is no real datum. A future export adapter needs an explicit projected CRS and surveyed transform before emitting geographic coordinates.
