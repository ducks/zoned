# Placeville · Can the neighborhood keep its grocer?

Run from the repository root.

~~~sh
make placeville-commerce commerce-scenarios
z=target/release/zoned
p=examples/placeville-commerce
"$z" -C "$p" commerce --year 2026 --json
"$z" -C "$p" commerce --from 1897 --to 2026 --csv
"$z" -C "$p" inspect household house:citizen:1929:24 --year 2026
"$z" -C "$p" inspect business cooperative --year 2026
"$z" -C "$p" impact --event east-grocery --json
"$z" -C "$p" replay --verify
~~~

Open dist/commerce/index.html offline. Choose Grocery purchases and search for `house:citizen:1929:24`. Select the store button to see the operating result and customer list. Grocer results shows every active store. Purchase markers share building locations. Search includes unmapped households and the legend counts them.

## Follow 510,000 cents

Three residents pool 2,900,000 cents in wages and 360,000 in outside income. After other costs of 2,700,000, they have 560,000 left. Circle Market is their preferred store but charges 630,000. They walk 396 seconds to Depot Cooperative and spend 510,000. The remaining 50,000 leaves the annual model. These are fictional annual amounts.

In 2026 the town pays 392,400,000 cents in wages. Household purchases and store sales both total 30,910,000 cents for 163 baskets. Both stores record losses. The town includes selected employers and only local grocery sales. The results depend on those assumptions.

## Four independent runs

The runner reads the Life chronology via the history symlink. The baseline copies the Life census inputs. Price and wage edits apply throughout Circle Market's operating years. The other runs add one of the Life scenario events in 2026. Results compare year-end states with the baseline.

| Change | Buying | Unaffordable | No eligible store | Sales in cents | Gained / lost purchase |
| --- | ---: | ---: | ---: | ---: | ---: |
| Baseline | 70 | 103 | 35 | 30,910,000 | — |
| Circle basket from 210,000 to 150,000 | 70 | 103 | 35 | 26,050,000 | 0 / 0 |
| Circle salary from 3,000,000 to 4,000,000 | 70 | 103 | 35 | 30,910,000 | 0 / 0 |
| Close Circle Market | 61 | 108 | 39 | 24,480,000 | 0 / 9 |
| Close Hill Steps | 65 | 49 | 94 | 30,570,000 | 28 / 33 |

The price change moves one household between stores. Raising pay changes wages in twelve households with no change in job assignments. Closing Circle Market costs twelve workers their jobs. Closing Hill Steps disrupts 68 jobs and changes 97 household wage totals. The count unable to afford groceries falls because many households lose access entirely. Read the three household columns together.

Open dist/commerce-scenarios/railway-impact.json for the affected IDs under commerce. Compare arbitrary runs with `target/release/zoned diff dist/commerce-scenarios/baseline.json dist/commerce-scenarios/price.json --json`. For an isolated price or wage test use [two stores](../two-stores/Zoned.toml) and the [model reference](../../docs/milestones/03-commerce.md).
