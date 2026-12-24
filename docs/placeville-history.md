# Placeville · A station, a town and two parking studies

This is a fictional chronology for the temporal prototype. The 1890 municipal charter belongs to this scenario. General Purpose Design's original static reference fixture and its establishment date are unchanged. The historical variant uses its own seed 42 and geography, so the 2026 surveys measure different cities.

Run make placeville-history from the repository root. Open dist/history/index.html locally. Previous, Next and the slider select 29 five-year sheets with a final step from 2025 to 2026. Each sheet uses the same boundary and the event list covers the interval since the preceding sheet. The atlas needs no server.

![Station Row in 1890](maps/placeville-1890.svg)

![Placeville in 2026](maps/placeville-2026.svg)

## Reproduce a split run

Use an isolated project to repeat the experiment even after building the atlas.

~~~sh
make build
z="$PWD/target/debug/zoned"
p=$(mktemp -d)
cp examples/placeville-history/Zoned.toml "$p/"
cp -R examples/placeville-history/history "$p/"
"$z" -C "$p" simulate --until 1950
"$z" -C "$p" timeline --from 1890 --to 1918
"$z" -C "$p" history mainline-station
"$z" -C "$p" render --year 1920
"$z" -C "$p" simulate --until 2026
"$z" -C "$p" inspect building mainline-station --year 1930
"$z" -C "$p" history mainline-coffee
"$z" -C "$p" history live-noods
"$z" -C "$p" history warehouse
"$z" -C "$p" analyze --year 1950
"$z" -C "$p" analyze --year 2026
"$z" -C "$p" diff --from 1950 --to 2026
"$z" -C "$p" replay --verify
"$z" -C "$p" render --from 1890 --to 2026 --step 10 --output-dir dist/history
~~~

The last command writes 15 SVG files under the temporary project's dist/history. The five-year atlas in the repository also includes 1975.

## What the journal says

Station Row was platted in 1890. The depot opened as a building in 1892. Station News began trading there in 1905. The depot became Placeville Union Station in 1918, retaining mainline-station as its ID. Mainline Coffee joined in 1974. Station News closed in 1998. The register annotation followed in 2000.

The Brass Spoon operated in the Railway Lunch Room from 1954 until 1968. Live Noods occupied the same building in 1994. The West Wharf Warehouse was built in 1914, lost its freight tenant in 1971 and was demolished in 1979. Wharf Square occupies part of that former industrial site. Testing in Production opened in 2026, the year its certificate arrived.

| Year | Buildings | Businesses | Walking streets | Railways | Districts | Plazas |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1890 | 2 | 0 | 8 | 1 | 1 | 0 |
| 1910 | 88 | 2 | 24 | 1 | 3 | 1 |
| 1930 | 102 | 4 | 38 | 2 | 5 | 1 |
| 1950 | 253 | 5 | 59 | 2 | 7 | 1 |
| 1975 | 254 | 4 | 61 | 2 | 7 | 1 |
| 1990 | 253 | 4 | 60 | 1 | 7 | 2 |
| 2010 | 312 | 5 | 82 | 1 | 10 | 2 |
| 2026 | 315 | 10 | 82 | 1 | 10 | 2 |

The 1950–2026 diff shows 183 additions, 13 modifications and six removals. The removals are freight, general-store, spur, station-news, timber and warehouse. The walking rule arrived in 2008 and tightened in 2018. In 2026 all 303 residential origins have a route, but just 154 reach a grocery in ten minutes. The other 149 exceed the target. Policy severity is warning.

## Reproducibility record

Verified on x86_64 Linux. A fresh run processed 137 years, 86 events and 14 checkpoints. The first 61 years applied 38 events. Resuming added 48 events over 76 years. All 82 archive files in fresh direct and resumed runs matched byte for byte, including the manifest and 65 event batches. Read-only commands preserved those bytes. The end-of-2026 state fingerprint was

~~~
6bcce82c5c95cd28be17bd3d0fcef62a3648f405f0fce813399e70ea1487a425
~~~

A proposed 1952 demolition after a rename failed because station-news still occupied the building. The 1950 commit remained readable. Adding an event in 1950 triggered drift detection. A new 1951 annotation was accepted. Run make test-simulation for independent process, replay, compatibility and transaction tests.
