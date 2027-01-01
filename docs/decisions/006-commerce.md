# 006 · Annual grocery purchases and operating results

Accepted for [Commerce model 1](../milestones/03-commerce.md). Builds on [annual population resolution](005-life.md).

## Context

Life assigns jobs with fixed compensation and selects a preferred grocery destination. Its weekly schedule represents intentions. Placeville deliberately includes only selected employers. Treating every person without a local job as having no resources would make the employment fixture determine the poverty model.

## Decision

Settle one annual grocery purchase per household after Life resolves. Make outside income and other costs explicit. Pool current wages and use a per-person basket so household size affects affordability. Use existing route scores to choose among affordable providers. Retain both the intended destination and the purchase. A price change can redirect sales while leaving walking coverage unchanged.

Use annual flows with no carried wealth. This avoids inventing ownership and inheritance rules for households that split, merge or disappear. Report unpaid costs and unspent funds. Validate payroll and sales across counterparties. External costs and income keep the town open to the wider economy.

Report a grocer's operating result without enforcing solvency. A shop can serve customers without local employees and pay wages in a loss year. Automatic closure would feed incomplete revenue data back into jobs, travel and housing outcomes. Test authored closures first. Revisit this boundary when funding, staffing and outside demand have explicit rules.

## Consequences

Commerce reads Life and never changes its decisions. A purchase can differ from a scheduled visit. Explain that distinction in both views. Reuse route trees within the census and retain only bounded decision evidence. Avoid a second clock, journal or routing pass over the graph.

Version the optional Commerce payload independently. A change to affordability, allocation or settlement semantics requires a new Commerce model version and replay fixtures. A change to Life choices also requires review of the Life version. Omitted Commerce must leave old artifacts identical.

## Implementation

Keep the Commerce model number on each accounts payload. Normalize policy limits into the existing census findings so validate and apply use one acceptance path. Share the current year's routing trees and filter eligible quotes with the same preference order as Life. Store explicit removals alongside changed maps. Reject duplicate keys and inconsistent removals. Opening an enabled archive audits annual accounting without route construction. Independent replay also checks physical eligibility using the existing Life verifier. This costs an additional linear traversal on archive open.
