# 03 · Commerce

**Model 1 · implemented.** Start with the [Placeville walkthrough](../../examples/placeville-commerce/README.md). See [decision 006](../decisions/006-commerce.md) and the [roadmap](../roadmap.md).

## Can the neighborhood keep its grocer?

A store is five minutes away. A household can only afford the store twelve minutes away. A street closure cuts off that second route. The first store is still open, and the household still meets a ten-minute walking target. Did it buy groceries? Which business lost the sale? Could either cover its costs?

Deliver an annual statement that answers those questions for one household, one grocer and the whole town. A reader must be able to follow the same cents through all three statements, rerun a single change and explain the difference. Treat every value as a fictional assumption in constant cents.

## Scope and inputs

Enable with an optional top-level `[commerce]` table. Require `[population]`. Resolve once at the reference census for static builds and once per census for simulations. Earlier years have no accounts. Omission preserves existing behavior, serialized bytes and fingerprints. Use the existing Life job terms and household membership.

Minimal addition to the [population walkthrough](../population.md), with illustrative annual amounts.

~~~toml
[commerce]
outside_income_per_resident_cents = 120000
other_cost_per_resident_cents = 1100000

[commerce.grocers.market]
basket_cents = 180000
unit_cost_cents = 110000
fixed_cost_cents = 600000

[[commerce.policies]]
id = "food-budget"
kind = "unaffordable_households"
threshold = 0
severity = "warning"
~~~

- Both per-resident amounts are required. Outside income represents earnings or support beyond modeled employers. Other costs are a first claim on income for all other needs. Neither implies a government program.
- Require one quote per grocery business operating at any census. Each quote gives the retail price and external supply cost per resident per year, plus the establishment's annual fixed cost excluding payroll and supplies. All fields are required unsigned 32-bit integers. Price must be positive. Costs may exceed price. Reject unknown fields, duplicate keys, missing quotes and references that never identify a grocery provider in the declared project. Allow future openings without exposing them to earlier decisions. A town with no providers may have an empty quote table.
- Terms are constant for the run. Follow the business ID through relocation. Use separate source variants for different terms. Do not change terms underneath committed history. Validate references against the full declared history even on a partial advance.
- Every assigned worker receives the job's full `annual_cents`, including zero. Vacant positions cost nothing. Include every employer in the payroll report. Only grocers have modeled sales and operating results. For a mixed business charge all payroll to the grocery operation and flag the limited revenue scope.

## Annual resolution

1. Finish structural changes and the existing Life decisions, including final jobs, homes and preferred destinations. Use closing membership for the whole year. A new arrival counts in full and an exited resident earns and consumes nothing. The last job held in a previous year creates no entitlement. Each active grocer can sell even with no assigned staff.
2. For each active household of size N, pool wages by worker and add N times outside income. Pay the lesser of income and N times other costs. Record unpaid other costs separately. The remainder is its grocery budget. Recompute each census. No savings, debt or balance transfer on split, merge or dissolution.
3. Consider all active grocers using Life's shared route trees, household limits, strictness, familiarity bonus and score. Use the same prior-year Life destination for familiarity. Rank by score then business ID. A quote fits if N times price is at most the budget. Select the highest-ranked feasible quote that fits. Buy exactly N baskets there or buy none. No partial fulfillment, stock limits, price preference among affordable stores or new random draws.
4. Keep Life's preferred destination, weekly intentions and coverage policies intact. Record the purchase separately. Without an eligible store preserve Life's failure reason, including missing origin. With eligible stores but no affordable quote report `unaffordable`, the cheapest eligible total and its shortfall. Break equal cheapest totals by ID. For a fallback show the rejected preferred quote and actual walk. Unspent budget leaves the modeled market at year end.
5. Aggregate payroll and sales, evaluate findings and commit accounts with the census. Losses are observable. Only an authored closure removes a provider or its jobs. A closure effective this year earns no sales and incurs no costs this year. A worker hired elsewhere earns the replacement wage.

## Accounting contract

Use checked integer arithmetic with at least 128-bit intermediates. Persist nonnegative amounts as u64 cents and signed operating results as i64 cents. Reject out-of-range results before commit. Preserve exact cents in JSON and avoid lossy conversion in the atlas. Stable ID order applies to statements and comparisons.

| Statement | Required reconciliation |
| --- | --- |
| Household | Wages + outside income = other costs paid + grocery spend + unspent budget |
| Grocer | Baskets = sum of buying household sizes. Sales = baskets × price. Operating result = sales − baskets × unit cost − payroll − fixed cost |
| Town | Sum of household wages = all employer payroll. Sum of grocery spend = grocer sales. Purchased baskets + residents without purchases = residents |
| Access | Buying households + unaffordable households + households without an eligible store = active households |

Report outside income, other costs paid and unpaid, unspent funds, non-grocer payroll, supply and fixed costs separately. The model has external sources and sinks. An operating loss needs no financing entry because there is no cash balance. Count negative results as losses, zero as break-even. Report unmet residents and households separately. Use null for ratios with no denominator.

## Smallest acceptance test

Two households can reach both stores. Both prefer Near. Far costs 60 cents per person and Near costs 100. Other costs and outside income are zero. A two-person household earns 150 from one job at Near. A one-person household earns 100 at a non-grocery employer. Both grocers pay 40 per basket and 10 fixed. Far has no employees.

| Run | Two-person purchase | One-person purchase | Total sales | Near result | Far result |
| --- | --- | --- | ---: | ---: | ---: |
| Baseline | Far, 120 | Near, 100 | 220 | −100 | +30 |
| Far price rises to 76 | None, short by 2 | Near, 100 | 100 | −100 | −10 |
| Far route cut at original prices | None, short by 50 | Near, 100 | 100 | −100 | −10 |

Only Far's access changes in the third run. Both households retain Near as their Life choice throughout. Baseline payroll is 250, unspent funds are 30 and three baskets sell. Test the exact threshold at 75, then remove both routes and assert a routing failure instead of a price failure. Run the same baseline twice across adjacent years to prove a loss alone leaves Near open.

## Persistence and inspection

Extend the resolved annual population batch with an optional versioned Commerce section. Keep Life model 1 unchanged. Store effective terms, employer payroll, household statements and grocer statements by ID. Include first-year rows, changes and explicit removals. Store current values in checkpoints. Derive totals from rows. Replay applies recorded writes without running choice or routing. Check arithmetic, active identities, service type, worker attribution and reconciliation on load. Reject unsupported versions, stale references and duplicate postings atomically. Keep compilation pure and all archive, report and atlas writes in adapters.

The CLI follows existing preview and committed-year rules.

~~~sh
zoned commerce --year 2026 --json
zoned commerce --from 2000 --to 2026 --csv
zoned inspect household HOUSEHOLD --year 2026
zoned inspect business BUSINESS --year 2026
zoned impact --event EVENT --json
~~~

- Include year, model version, units and both sides of each reconciliation in the town report. CSV has one row per census. A requested year without accounts returns a diagnostic. Distinguish missing results for non-grocers from a zero result.
- Household inspection shows wage contributors, deductions, budget, preferred and purchased destinations, screening counts, price, walk and failure details. Business inspection shows staff, customers, baskets and operating terms. Derive customer lists from purchases.
- Diff and impact report changed buyers, wage changes, lost sales and transitions into or out of loss. Distinguish closure from zero sales. Link recorded structural dependencies using Life's annual association rules. Use independent runs for counterfactual claims.
- Add one optional Commerce policy, `unaffordable_households`, an inclusive maximum count with affected IDs. Follow Life's severity and acceptance rules. Show access failures alongside it so loss of access cannot masquerade as improved affordability.
- Add offline atlas layers for purchase outcomes and grocer results, with text labels, signed values and links between household and store. Keep households without a mapped origin in totals and search.

## Delivery and evidence

Each checkpoint includes tests, a working example and updated reference documentation.

| Stage | Deliverable | Exit evidence |
| --- | --- | --- |
| C0 · Baseline | Capture existing example bytes and measure Life across provider counts. Vary walking limits and salaries independently. | Record timing, memory and allocation changes. Confirm shared routing produces identical choices before optimizing. |
| C1 · Income | Parse terms and compute pure household and payroll statements. | Static fixture covers zero pay, vacancies, multiple earners, unmet other costs, invalid references and overflow. |
| C2 · Purchases | Reuse provider trees, settle baskets and reconcile operating results. | Hand-worked table passes. Test ties, declarations in reverse order, strict limits, no homes, no providers and empty census. |
| C3 · History | Version and persist statements. Support preview, resume, replay and snapshots. | Test birth, split, merge, exit, retirement, relocation and closure. Compare uninterrupted and resumed bytes, reject corrupt postings and preserve the previous manifest on failure. |
| C4 · Inspection | Ship CLI, policy, comparison and atlas views. | Trace one purchase both ways. Test exact threshold, failing acceptance, historical queries, CSV totals and offline navigation. |
| C5 · Placeville | Add a separate inhabited Commerce example and scenario runner. | Document local reproduction steps, measured outcomes and benchmark deltas. Review artifacts before merge. |

For C5 reuse Life's chronology and census inputs. Keep all municipal terms under examples. Compare baseline against independent changes to one price, one payroll rate, one closure and one walking connection. A wage edit can change job selection under Life. Report assignment changes separately from pay changes. Run a fixed-assignments microfixture to isolate the wage effect. Record who gained or lost purchasing access, where sales moved and how payroll and results changed. Do not tune assumptions to force a profitable town.

Run `make check`, `make examples`, existing history and Life targets, and `make placeville-commerce` and `make commerce-scenarios`. Compare disabled artifacts against the recorded baseline, including the Life replay fingerprint. Measure 100, 1,000 and 10,000 residents with one and many providers, annual time, peak memory, archive size and replay cost. Check that Commerce builds no additional shortest-path trees. Document platform limits.

## Implementation record

The pure resolver lives in crates/zoned/src/population/commerce.rs. Accounts are available at City.population.commerce and the annual summary is in .zoned/build/commerce-report.json. An enabled archive checks posting arithmetic on open. Full verification checks walks and strict access. Settlement reuses the existing provider trees and scans eligible offers again after job allocation. Commerce adds no dependencies.

~~~sh
make build
target/debug/zoned -C examples/two-stores commerce --json
target/debug/zoned -C examples/two-stores inspect household pair
target/debug/zoned -C examples/two-stores inspect business far
~~~

The [two-store fixture](../../examples/two-stores/Zoned.toml) uses market for Near and far for Far. The pair earns 150 cents and pays 120 at Far. The solo household spends all 100 cents at Near. In the integration tests, changing the pair's wage to 200 moves its purchase to Near while both jobs stay fixed. A two-minute strict limit excludes Far. One minute excludes both.

The [Placeville run](../../examples/placeville-commerce/README.md) verified 216 events through 2026 with fingerprint `0650f588b5c9f9bcfa7278f2a647dd57047fe3783b94b42bd5fbfb2a92a6e7df`. Life and History retained their recorded fingerprints. The Life build, atlas and scenario files matched the pre-Commerce baseline byte for byte on x86_64 Linux. See [performance](../performance.md) for measured costs.

## After model 1

Use measured losses to decide whether to model reserves, credit and next-year closures. Those rules need explicit treatment of outside sales, mixed businesses and funding. Defer endogenous prices, inventory, staffing requirements, rent, savings, taxes, subsidies and autonomous investment. Government can later consume dated payroll and sales without changing historical purchases.
