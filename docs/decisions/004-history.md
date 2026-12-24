# 004 · Annual event sourcing (accepted)

Keep declarative acceptance and historical time independent. Persist the compiled initial City once. Store resolved entity and policy changes in chronological order so replay never runs a generator or chooses a parcel again. A checked annual clock and stable intra-year order give an unambiguous end-of-year view. Future systems can propose typed events before resolution.

Use immutable content-addressed event batches and an atomic manifest pointer. Publish a whole advance only after validation. A failed invocation leaves the previous manifest authoritative. Snapshots cache a verifiable prefix and may be discarded. City and routing stay in the existing library.
