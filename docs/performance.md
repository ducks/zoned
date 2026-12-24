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

## Life model 1

Run make population-bench for the release harness in crates/zoned/benches/life.rs. Measured during this milestone on an Intel Core i7-7700K at 4.20 GHz, x86_64 Linux, Rust 1.100.1. Median of three consecutive release process runs at 95939ab, before the final capacity reference checks. Times in milliseconds. No CI latency requirement.

| Generated | First census | Next year | Next ten | Statistics | One history | Replay to 2010 | Close + compare | Log bytes |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 2.336 | 2.089 | 17.407 | 0.008 | 0.005 | 0.221 | 2.064 | 366939 |
| 1000 | 8.405 | 6.882 | 48.815 | 0.077 | 0.040 | 2.048 | 7.682 | 3263870 |
| 10000 | 84.790 | 64.910 | 537.058 | 0.991 | 0.280 | 27.063 | 86.195 | 32116421 |

The first census includes generation, unit and job matching, walks, validation and fingerprinting together. The harness uses Alder Bay with 150 units per building, one market with floor(N/3) positions, annual demographic trials and a 2012 closure. The history query scans events for citizen:2000:0. Log size is compact JSON through the closure. Peak child RSS across the runs was 155104 KiB.

For inhabited Placeville the median 137-year in-memory advance took 281.148 ms, full replay 8.570 ms, archive open 45.373 ms and reconstruction of 1975 from an open archive 4.734 ms. One separate release atlas run, including archive load, wrote 31 dates in two themes in 677 ms. du -sb measured 6293323 bytes including the 1365853-byte index. A clean archive used 14043237 bytes and the build directory 2120160 bytes. Rebuilds retain prior immutable objects and can consume more space.

Each census clones the active city and stages population rows including terminal biographies. Resolution scans historical rows and rebuilds ordered vacancies. Typical unit selection is logarithmic in vacancies within each capacity band. With P providers and graph V,E, routing builds P shortest-path trees each year, storing up to P × V distances. Worker and service selection can still scan all providers per applicant. Census percentiles sort finite resident samples. Each journal entry carries capacity maps plus changed rows. Replay merges ordered updates. An open archive holds the entire resolved log. The synthetic benchmark varies residents while keeping provider count fixed. Measure many-provider cities before extrapolating these timings.
