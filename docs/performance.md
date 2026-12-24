# Initial baseline

Run make bench. Median of 31 in-process samples in microseconds, release mode, Rust 1.100.1, x86_64 Linux, Intel i7-7700K. No disk I/O. These single-machine observations are approximate and unsuitable as CI limits.

| Stage | Alder Bay | Placeville |
| --- | ---: | ---: |
| Grid, subdivision and footprints | 56 | 514 |
| Intersection splitting | 2 | 10 |
| Walking graph including splitting | 9 | 64 |
| One walking policy | 21 | 330 |
| City serialization without reports | 91 | 680 |
| SVG | 90 | 756 |

Alder Bay (examples/neighborhoods) has 15 walking streets and 87 edges. Placeville has 24 and 590. Stages overlap. For L lots, R authored reservations and N entities, generation costs O(LR + N log N). Splitting S lines tests O(S²) pairs, with logarithmic insertion per cut. Frontage grouping by Y can still compare several collinear segments with the same homes. Sorted adjacency and heap routing cost O((V + E) log(V + E)) per policy. Ordered entity traversal adds home indexing costs. Serialization and fixed-pass drawing scale with model and output size. Profile candidate pruning before introducing parallelism.

## Annual history

Run make bench-simulation. Median of 11 release samples on the same x86_64 Linux host using rustup Rust 1.100.1. Timings include construction of returned values and exclude dropping them.

| Workload | Median |
| --- | ---: |
| Initialize and advance Placeville 137 years, 86 events, in memory | 18.68 ms |
| Open and validate persisted archive | 2.53 ms |
| Reconstruct from loaded genesis and log | 0.44 ms |
| Read and validate the 2020 checkpoint and advance through 2026 | 1.56 ms |
| Query station history in a loaded archive | 1.89 µs |
| Generate 29 SVG strings in a forward traversal | 22.73 ms |
| Initialize and process 5000 annotations on empty land over 137 years | 14.57 ms |

The schedule is sorted once per engine initialization. Each eventful year stages a live-city copy. Empty years advance without city copies. Infrastructure edits check connectivity immediately, while other graph changes share an end-of-year rebuild. District events can be large because their resolved output includes all generated entities. Archive opening reads and checks every committed record. An entity query scans the log. Checkpoint lookup skips prior transitions but disk decoding and validation cost more than replaying this small in-memory journal. No general speedup is claimed. Before adding people, measure larger occupied cities, especially copy cost, relationship scans, annual routing and retained unreferenced objects.
