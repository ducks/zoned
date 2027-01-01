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

## Commerce model 1

Run `make commerce-bench`. The release example adds one strict authored resident to N generated people in Alder Bay. It varies active grocery providers while holding market positions at floor(N/3). After the first census it advances ten years, reconstructs the last year from genesis and serializes eleven annual batches as compact JSON. No arrivals or demographic trials after initialization. The figures below are medians of three local process runs per cell on x86_64 Linux. Each pair shows Life alone / Life with Commerce. Annual time is the ten-year mean in milliseconds. Peak process RSS includes log serialization and was collected with wait4. Timing varies with machine load.

| Generated | Providers | Annual ms | Replay ms | Log bytes | Peak KiB |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 1 | 2.22 / 2.18 | 0.21 / 0.23 | 228191 / 260864 | 6016 / 6144 |
| 100 | 16 | 2.93 / 2.90 | 0.23 / 0.24 | 228279 / 263613 | 6272 / 6656 |
| 1000 | 1 | 5.16 / 9.05 | 1.86 / 2.09 | 2069722 / 2412406 | 15004 / 16756 |
| 1000 | 16 | 6.20 / 8.15 | 1.93 / 3.29 | 2070687 / 2416332 | 15456 / 16956 |
| 10000 | 1 | 50.32 / 66.13 | 26.33 / 30.01 | 20559060 / 24001925 | 104812 / 129824 |
| 10000 | 16 | 66.52 / 101.10 | 29.52 / 37.00 | 20573098 / 24026525 | 104968 / 130972 |

Before Commerce, the 10,000-person Life trial took 47.67 ms per year with one store and 58.26 ms with sixteen in a single run. At N = 100 with one provider, tightening the authored resident's walk from 30 minutes to one changed the grocery outcome to mandatory_limit. Independently setting pay to zero kept 33 positions filled. The two-store test isolates a wage change that moves a purchase between stores.

Commerce reuses the current census's trees and adds a second scan of grocery providers per household with a destination. Sparse rows limit journal growth when accounts stay stable. Opening a Commerce archive also checks arithmetic and active references for each census. In-memory replay times above exclude disk reads and this archive audit.

A clean Placeville Commerce simulation interrupted after 1975 and resumed through 2026 used 15,744,469 bytes under .zoned/simulation. Its build matched the uninterrupted run. The offline atlas occupied 6,531,078 bytes across 31 survey dates in two themes. Sizes use du -sb and exclude unreferenced objects from older rebuilds.
