# Querying a committed history

Use -C before or after the command to select a project. The examples assume the binary is on PATH and the current directory contains the simulation. Endpoints are inclusive unless noted. --json gives structured stdout. Diagnostics go to stderr. Commands use exits 0 for success, 1 for input, integrity or execution errors and 2 for usage errors. Policy results on a historical city are observations. Exit 3 is reserved for blocking declarative validation or acceptance.

| Command | Result |
| --- | --- |
| zoned simulate [--until 1950 or --years 10] [--dry-run] [--rebuild] | Advance the project through an inclusive year. Default target is end_year |
| zoned timeline --from 1900 --to 1950 | Committed events in execution order. Either bound can be omitted |
| zoned timeline --type business.open --entity mainline-station | Filter by exact kind and direct or related ID. JSON includes resolved writes |
| zoned history warehouse --year 1979 | Lifecycle through year end. Default is latest. JSON gives in_genesis, creation and retirement years when known and related records |
| zoned inspect --year 1950 | Complete local JSON city snapshot with active policies and measurements |
| zoned inspect building mainline-station --year 1950 | One active entity |
| zoned diff --from 1950 --to 2026 | Net endpoint changes as JSON using the normal snapshot diff |
| zoned analyze --year 1950 | Counts and policy evaluations. Without a date use the current committed year |
| zoned analyze --from 1890 --to 2026 --step 10 --csv | Annual samples as CSV. Use --json instead for complete policy reports |
| zoned render --year 1950 --theme light --format svg | Write a dated sheet. Dark is the default |
| zoned render --from 1890 --to 2026 --step 10 --output-dir sheets | Export cityid-YEAR.svg files relative to the project unless an absolute directory is given |
| zoned replay | Reconstruct the latest city from genesis and print its snapshot |
| zoned replay --verify | Check authoritative bytes and compare the replayed fingerprint with the committed one |

## Reading the results

Historical render defaults to .zoned/build/history. It writes only the requested outputs. Use separate directories to retain both themes. All maps use the genesis boundary. Industrial, commercial and mixed-use areas have red, ochre and teal tints. Nonresidential buildings use red footprints. Very short street labels are suppressed. Long names and clustered markers can still collide. Range sampling requires both endpoints, defaults to step 1 and includes the final year even after a short step.

An unknown ID is an error. A known ID created later in committed history reports not_yet_created. Other statuses are active, closed, demolished, removed and repealed. Future uncommitted definitions supply no evidence of existence. Genesis entities have no invented creation year. End-of-year inspection omits retired entities. Use history to see their last changes.

Use timeline --from 1951 --to 2026 for **activity after** the end of 1950. A business that opened in 1954 and closed in 1968 appears twice in this timeline and nowhere in the net 1950–2026 diff. The net diff reports policies under accessibility. Counts of physical additions differ from event counts because a single district event can create many entities.

Street counts include grid centerlines, with railways counted separately. Edges count undirected walking links after splitting. Walking reports use that year's service entrances and network. Services at a building use the point on its horizontal frontage. Residential origins still include the walk from their doors. See docs/accessibility.md for distance assumptions. Use population separately for synthetic residents. No patronage or economic inference is included.

## Historical residents

history ID follows individuals through the household they belonged to each year, including former and deceased residents. Inspect a building or business with --year to see its occupancy roll. history ID --json includes related population events when available. The population and routine commands use committed year-end views. The atlas in dist/life uses sparse row changes, including route coordinates from descending shortest-path distances on the active graph. See docs/population.md and examples/placeville-life/README.md.
