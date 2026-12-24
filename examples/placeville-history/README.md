# Placeville · The historical survey
Run make placeville-history at the repository root. Open dist/history/index.html. The six files under history are the editable schedule. Read docs/placeville-history.md for a fresh split run and docs/events.md for the event schema. All dates and occupancies here belong to this fictional scenario.

For a revised past, run target/debug/zoned -C examples/placeville-history simulate --rebuild --dry-run first. Repeating without --dry-run replaces the active history. Ordinary historical reads require only the committed local archive.
