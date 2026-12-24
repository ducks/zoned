# Life v1 · population reference

Life turns an annual city into a synthetic census. All assumptions below are invented. Repeating the computation reproduces a particular set of assumptions. It does not establish what people would really do.

## Start a census

From the repository root with Cargo and Make, create an empty working directory and start from the connected street and market example.

~~~sh
make build
z=target/debug/zoned
p=$(mktemp -d)
cp examples/connected/Zoned.toml "$p"
cat >> "$p/Zoned.toml" <<'TOML'

[population]
reference_year = 2000
initial_residents = 24
seed = 77

[population.jobs.market]
positions = 6
annual_cents = 2800000

[[population.people]]
id = "kit"
name = "Kit Vale"
born = 1972
arrived = 2000
household = "ferry"
preferences = { minutes = 12 }

[[population.orders]]
year = 2000
citizen = "kit"
workplace = "market"

[[population.policies]]
id = "beds"
kind = "unhoused"
threshold = 0
TOML
"$z" -C "$p" check
"$z" -C "$p" build
"$z" -C "$p" population
"$z" -C "$p" inspect citizen kit
"$z" -C "$p" routine kit --day 1
"$z" -C "$p" validate
~~~

This static example resolves once. To add history, append the following table, then run simulate and replay --verify.

~~~toml
[simulation]
start_year = 2000
end_year = 2040
~~~

## Configuration

The presence of [population] enables Life. Omit it to retain the original compiler and archive formats. All years are integers from 1 through 9999. A biography uses calendar years at annual resolution. Age is year minus birth year, capped at death. Every birthday, including February 29, has passed at the census. There are no subannual lifecycle queries.

| Field in population | Meaning |
| --- | --- |
| reference_year | Required first census inside the simulation range. Earlier years have no census. |
| seed | Unsigned integer. Defaults to city.seed independently of the spatial simulation seed. |
| initial_residents | Generated people at the first census, default 0. Authored arrivals are additional. |
| cohorts | Table mapping later years to extra immigration counts. Each count and the initial count may be 0–100000. |
| homes | Building ID to inline table with units (0–1000) and capacity (1–65535 per unit). Quote generated IDs containing colons. |
| jobs | Business ID to positions (0–65535) and optional annual_cents (unsigned 32-bit integer, default 0). Unlisted businesses offer no jobs. |
| people | Authored biographies. Each needs id, name, born, arrived and household. Optional died or departed must follow arrival. No automatic return. |
| orders | One per year and authored citizen. Supply year, citizen and one or more of join (household ID), home (building ID), workplace (business ID). |
| policies | List of limits below. Policies are active at every census. |

The [population.assumptions] table controls generation.

| Field | Default and units |
| --- | --- |
| size_weights | [3,4,2,1] for successive sizes starting at one. Up to 64 weights. The last group can be shorter. |
| age_weights | [2,7,1] for 0–17, 18–64 and 65–85 at generation. Uniform within band. Birth year is clamped to year 1. |
| given and family | Nonempty printable string arrays. Defaults are short invented pools in population/mod.rs. Order matters. Duplicate names are allowed. |
| default_home | One unit with room for five in each active residential footprint. Zero units can exclude a building. |
| retirement | First retired age, 65 by default, range 19–100. Participation begins at 18. |
| walking_minutes | Inclusive grocery coverage target, 15 by default. |
| participation and strict | 850 and 100 per thousand respectively, sampled once per generated citizen. |
| birth | Annual probability per continuing household with at least one surviving member aged 18–45. At most one synthetic birth per eligible household. |
| death and senior_death | Annual mortality below 65 and at 65 or older. |
| immigration | One potential arrival per opening resident each year. |
| emigration | Annual departure chance per surviving generated resident. |

Weights are unsigned 16-bit integers with positive sum. Selection uses an integer draw modulo the sum and cumulative intervals. All five demographic rates default to zero. Each is a separate per-thousand trial in 0–1000, using draw modulo 1000 below the rate. No fractional carry. With zero residents, only an explicit cohort or biography can bring arrivals. Authored people follow their own exit dates. Their households can gain synthetic members. Limits are 250000 historical citizens and 500000 simultaneous units.

An authored person's optional preferences table defaults to minutes = 30, strict = false, participates = true, income_weight = 1 and stability_seconds = 180. Minutes are positive. Income weight ranges from 0 to 10. Generated preferences use 5–40 minutes, 0–4 income weight and 0–300 seconds of familiarity. Names have no effect on behavior.

## Annual decisions

1. Resolve structural events in regular priority and ID order. Rebuild walking edges. Only eligible buildings and operating businesses expose capacity.
2. Sample immigration from the opening census. Apply exits with death first. Resolve household births, new cohorts and authored arrivals. A later arrival in its birth year counts as a birth for authored citizens. At initialization count everyone separately.
3. Apply membership orders sorted by citizen ID. A new join target creates a new household, an existing one merges members into that group. The original ID survives until its last member leaves. Empty groups dissolve at phase end and cannot be reused. A group without adults is flagged supported and keeps competing for housing. The model assumes municipal support without assigning guardians.
4. Keep valid units unless an order requests a move. Give orders first choice of vacancies, then displaced groups, then other applicants. Rank within a class by ascending housing draw and then ID. Select the smallest fitting capacity, then building ID and one-based unit number. A group that outgrows a unit releases it. One household per unit. Missing or full mandatory assignments fail the year. Ordinary failure preserves a household without an origin, retried next year.
5. Retain eligible existing workers, except those ordered elsewhere. Fill remaining positions with ordered applicants first and then other seekers, using ascending employment draw then ID. A binding order cannot evict an incumbent. One job per person. Workers without a valid walking route lose that job. Retirement and exits release it. Capacity and fixed compensation are modeling inputs. No money changes hands.
6. Select household groceries from businesses providing grocery and individual discretionary visits from coffee providers. Reconsider services annually. All journeys use the shortest pedestrian path from residential frontage to the business entrance plus door access. Round total millimeters divided by walking_mm_s up to whole seconds. No origin, no provider, full, disconnected and mandatory limit are distinct outcomes. Unassigned jobs remain visible as seeking.
7. Validate, compute findings and commit one resolved population.year record for the year. A failed annual transaction leaves the prior in-memory state intact. A failed CLI invocation leaves the prior manifest intact.

Routing shares a Dijkstra tree per provider. Walking is the only mode. Strict travelers reject a walk above their limit. Other travelers pay the excess seconds as an additional cost. Minimize walking seconds plus excess minus floor(annual_cents / 10000) times income weight minus stability_seconds for the same destination. Ties prefer the lower ID. An eligible incumbent worker is considered against that job alone. Grocery preferences take the group's shortest limit and become strict if any member requires it, with a 180-second familiarity bonus. The municipal target is independent of these limits. A familiar store may remain selected when another is closer.

Choices keep the selected ID, start year, seconds, score, reason and counts screened by reason. The counts describe the specific decision, including limited consideration for retained jobs. Orders bind for a year. Later changes remain possible. Queue keys in explain show deterministic priority if competition is needed.

## Queries and reports

Use the existing -C directory and --json flags. Life reads committed history first. With no archive and no date, it previews source. Explicit dates require committed history. Static projects have only the reference census. Structural build, plan, apply and validate with a temporal population always preview source through simulation.end_year. Set that horizon before planning. simulate alone advances the archive.

~~~sh
p=examples/placeville-life
z=target/release/zoned
"$z" -C "$p" population --year 2026 --json
"$z" -C "$p" population --from 1897 --to 2026 --step 5 --csv
"$z" -C "$p" population citizens --workplace mainline-coffee --limit 5
"$z" -C "$p" population citizens --unemployed --offset 10
"$z" -C "$p" population households --unhoused
"$z" -C "$p" population households --unreachable
"$z" -C "$p" inspect household mill-family --year 1975
"$z" -C "$p" inspect business grocer --year 2026
"$z" -C "$p" explain margaret-holloway --year 1975
"$z" -C "$p" routine margaret-holloway --year 1975 --day 1
"$z" -C "$p" activity --year 1975 --day 1 --at 08:55
"$z" -C "$p" impact --event reuse-home --json
"$z" -C "$p" impact --from 2021 --to 2023
~~~

Lists include active rows in ID order, 25 by default. The unreachable filter includes every household without a selected store. Range output skips pre-census years, includes the end and reports each sampled year's own flows. Use step 1 to total an interval. The time series describes closing counts. Each row obeys opening + initialization + births + immigration − deaths − emigration = residents. Displacement includes loss of capacity through growth. The annual relocated counter counts same-year replacement after displacement.

The representative week schedules work Monday through Friday 09:00–17:00, groceries Saturday 10:00–10:45 for household members and coffee Sunday 10:00–10:30. Missing visits leave home time. Walks precede and follow visits. Intervals are half open, in seconds from midnight. Missing origins and walks too long for a day are unknown in activity. These are intentions, with no traffic or tracked locations.

## Policies and statistics

Each population policy requires id, kind and threshold. Severity defaults to error. Warning is spelled warning. validate and apply exit 3 on failed errors. Build and historical simulation retain the measured state.

| Kind | Test |
| --- | --- |
| unhoused | Households without a unit at most threshold |
| unemployment | Seekers / (employed + seekers) at most threshold basis points |
| vacancy | Vacant units / units at least threshold basis points |
| grocery_coverage | Residents whose selected grocery is within walking_minutes / residents at least threshold basis points |

Basis points are floored before comparison, range 0–10000. Zero denominator gives null and not_applicable. Unavailable censuses raise a diagnostic. Participation uses all residents as denominator. Mean household size is floored in hundredths. Capacity is total places across units. Median and P95 use nearest rank, one-based ceiling of N times the percentile. Each household contributes one finite walking time per member. Exclusions are no_origin and unreachable (including rejected, absent or disconnected stores), whose sum is unmet. Reachable means a selected, feasible destination. Fixed housing and food are the only essential needs counted here.

The annual findings expose actual, applicable, affected IDs, threshold and blocking status. Vacancy is an aggregate capacity constraint without individual violations. Annual municipal impact includes all changes between endpoints. The linked field for --event contains recorded associations to that event. Network changes are potential contributors to route changes in the same year. A link alone cannot establish isolated causation. Run the same-year experiments in examples/placeville-life/README.md for controlled comparisons.
