# 005 · Annual population resolution

Accepted for Life model 1.

Use the compiler's ordered Id keys, Year and City. Authored IDs use the existing grammar. Generated candidates use citizen:Y:N, groups use house: plus the first candidate ID, and synthetic births use birth:Y:HOUSEHOLD. These names are scoped to a municipality. A cohort ordinal is fixed at creation, independent of subsequent moves or attrition. A unit is a building and one-based slot. A tenancy is a household, unit and since year. Employment is a citizen, business and since year. One of each can be active. A move or termination closes the prior interval at that year. Vacancies have no resident record.

Use independent BLAKE3 draws and integer comparisons. Reuse occupied units and eligible jobs before seeded competition to reduce churn. Use deterministic small-first fit, a finite worker queue and shared destination trees. A sparse resolution record costs less than daily logs and lets replay survive changes in how choices were made. Store counts of screened alternatives in each choice rather than an unbounded trace. Household resources, jobs and needs are resolved in a fixed order, with no feedback loop.

After authored changes, append one population.year Applied record keyed by ~life:Y at maximum priority. This always sorts after authored IDs. The frame contains effective capacities, model version, seed, annual flow and policies. Changed rows contain complete resolved values including terminal rows. Semantic events use life:Y:KIND:SUBJECT. An event can refer to structural IDs and other same-year event IDs. These associations describe observable dependencies or network invalidations, without asserting independent causal effects for simultaneous changes. The record is one atomic batch. Replay applies only its typed writes. Snapshots include City.population and are disposable. No independent census database.

Moving a member into a new group implements a split. Moving the remaining members into another implements a merge. Preserve displaced groups and unsupported needs. Keep age derived from annual dates and derive schedules on demand. These simplifications permit century-scale runs while keeping limitations visible.

Add a future decision rule upstream of Delta generation. Give it a new named draw, record the outcome and update the model version for changes in semantics. Add replay, negative and accounting tests. Future economic accounting may consume dated job assignments and fixed compensation. These inputs confer no income or market behavior today.
