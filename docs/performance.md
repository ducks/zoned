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
