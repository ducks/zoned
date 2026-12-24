# Placeville · An Inconvenience Called People

The committee has determined that residents require somewhere to live.

This project shares the 86 municipal events in examples/placeville-history/history via a relative directory symlink. Keep both directories together. For a standalone copy use cp -rL on this project's history directory and copy Zoned.toml. The reference year is 1897, when Mill Cottages opens twelve residential buildings. Eighteen generated residents and two authored arrivals form eight households. Earlier maps have no census.

Eleven authored people appear over the century. Two larger homes can hold twelve people each. All others default to five. Job counts are explicit, limited, and deliberately incomplete. The large number of job seekers illustrates that the featured employers alone cannot support the town. All compensation is fictional. The 57% unemployment warning threshold is a regression guard just above this fixture's baseline, with no normative interpretation.

## Follow one family

~~~sh
make placeville-life
p=examples/placeville-life
z=target/release/zoned
"$z" -C "$p" history lee
"$z" -C "$p" history margaret-holloway
"$z" -C "$p" inspect citizen margaret-holloway --year 1975
"$z" -C "$p" inspect household mill-family --year 2021
"$z" -C "$p" impact --event reuse-home --json
"$z" -C "$p" inspect household mill-family --year 2022
"$z" -C "$p" diff --from 2021 --to 2022 --json
"$z" -C "$p" replay --verify
~~~

Lee Holloway was born in 1906, selected timber in 1924, moved with mill-family in 1950, retired in 1971 and died in 1983. Margaret joined the same household at birth in 1948. Her 1975 inspection begins with these measured values.

~~~text
Margaret Holloway · margaret-holloway · 1975
Born 1948 · age 27 · Resident
Household mill-family · garden:block:3:0:lot:1:0:home unit 1
Employed mainline-coffee · 631 s walking
Groceries mandatory_limit · coffee mainline-coffee · 631 s walking
~~~

Her eight-minute preference was soft. A stricter household member constrained shared grocery trips. She retired in 2013. The 2022 reuse-home event converted the household's building to commercial use. There was no suitable vacancy. Look for life:2022:displaced:mill-family in linked. A second displacement in that year's total is unrelated to this conversion. Circle Market moved into the property in 2023.

Open dist/life/index.html locally. Search Margaret and drag to 1975. Switch the layer to Survey for a clearer view of her route, then compare 2022. Try mainline-coffee for employees. Select a footprint or enter its ID to inspect housing and workplace rolls. The map samples five-year intervals plus the first populated year, structurally linked displacement years and the end. The displacement layer uses surviving sites. The CLI covers intermediate years and all former residents.

## Independent experiments

~~~sh
make scenarios
target/release/zoned diff dist/scenarios/baseline.json dist/scenarios/market.json --json
target/release/zoned -C examples/placeville-life inspect citizen bea --year 2026
target/release/zoned -C examples/last-home population households
target/release/zoned -C examples/last-home explain one
~~~

The scenarios example simulates the baseline and each variant independently from genesis. Ordinary event files live in scenarios/. The housing run adds an override for a new sixteen-unit building in addition to eleven ordinary units. Results and full affected IDs are in dist/scenarios/NAME-impact.json. Re-run after editing a scenario. No accepted city or archive is replaced.

| Experiment | Measured difference at the end of 2026 |
| --- | --- |
| A · market | Circle Market closes. Bea and 11 other workers lose jobs. No replacement positions. 97 households change shopping, 93 select alternatives, four lose access. Unemployment rises from 5544 to 5952 basis points and the warning changes to fail. |
| B · demolition | Four residents of house:citizen:1897:1 lose their cottage. The household finds a replacement. One fewer unit, four household grocery changes. |
| C · housing | 27 additional units. Fourteen households find suitable accommodation. Vacancies rise from 109 to 122. The housing warning clears. |
| D · railway | Railway works close Hill Steps, the pedestrian connection for North Hill. 130 commute assignments or times change, 68 baseline workers lose their original job, six of them take replacements. 59 households lose grocery access. |
| E · lifetime | The runner checks Margaret's birth, employment, retirement and displacement. Inspect Lee for a complete lifetime. |
| F · last home | Two residents share a display name. Blue wins the only unit by seeded priority. Red reports no_suitable_vacancy. The shelter error blocks acceptance. Reversing declaration order produces identical bytes. |

In A, ten households newly fall outside the target while the count of residents within ten minutes **increases** from 211 to 217. The model rewards familiarity. Closing the familiar store forces some households to select a nearer provider. The median finite walk increases from 559 to 569 seconds. These measures answer different questions.

In D the elevated railway itself has no pedestrian edges. The intervention removes a real walking connection. The differences include competition for positions vacated by others. Endpoint job changes compare assignments across two possible 2026 outcomes and can include people hired during 2026. The annual employment flow instead compares against the preceding year.
