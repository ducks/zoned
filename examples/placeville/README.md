# Placeville · You Are Here.

General Purpose Design · Established 2026-12-23 · https://placeville.town

Placeville began as fictional businesses and visual identity studies. Its municipal mark comes from two streets and a circular public plaza. Main Street runs north through the origin. Railroad Avenue rises one meter north every four east. General Purpose Circle is their pedestrian gathering space. Mainline Coffee is at 124 Railroad Avenue.

The grid, other entrance positions, regional railway, secondary squares and Circle Market are provisional. Live Noods, Grounds Crew, Runner Up and General Purpose Design share this first survey. The independent town map can replace these coordinates in Zoned.toml. A river, public waterfront, green corridor and future neighborhoods remain planned. The design draws on the Pacific Northwest and walkable European and Japanese towns. Walking, cycling, mixed uses and transit are priorities. Only walking is analyzed.

## A grocery proposal

From the repository root, run these commands in a development shell. The experiment uses a temporary copy.

~~~sh
make build placeville
z="$PWD/target/debug/zoned"
work=$(mktemp -d)
cp examples/placeville/Zoned.toml "$work/"
"$z" -C "$work" build
cp "$work/.zoned/build/city.json" "$work/before.json"
"$z" -C "$work" inspect street railroad
"$z" -C "$work" render --format svg --theme light
"$z" -C "$work" validate
~~~

Expect validation exit 3. At 1.45 m/s the 10-minute distance budget is 870 m. 512 of 518 homes are within it (98.84%). The longest reachable walk rounds up to 667 seconds. Read .zoned/build/report.json for the six IDs. This is building coverage. People have yet to be enumerated.

~~~sh
sed 's/at = \[80, 20\]/at = [480, 120]/' examples/placeville/Zoned.toml > "$work/Zoned.toml"
"$z" -C "$work" build
"$z" -C "$work" diff before.json .zoned/build/city.json
~~~

Circle Market moves along Railroad Avenue. Coverage drops to 376 of 518. The diff lists grocer under geometry and services and records a grocery-access regression. No accepted state has changed.

## A passing proposal

~~~sh
trial=$(mktemp -d)
cp examples/connected/Zoned.toml "$trial/"
"$z" -C "$trial" plan --json
~~~

Review the change lists. Pass the returned token as TOKEN in `"$z" -C "$trial" apply --plan TOKEN`. A subsequent plan has empty changes. Compare examples/neighborhoods to see the effect of removing the west connection. Extending the street also reserves land, so the two examples have different origin counts.

## Targets under discussion

| Destination | Minutes |
| --- | ---: |
| Public green space | 3 |
| Transit stop | 5 |
| Grocery, primary school, pharmacy | 10 |
| Healthcare clinic, community center | 15 |

Only grocery access is configured. Other targets need actual destinations and access assumptions.

## Updating the printed sheets

Run make placeville and `target/debug/zoned -C examples/placeville render --theme light`. Inspect both sheets under .zoned/build before copying map.svg and map-light.svg here and running make check. The theme uses Municipal Slate, Document Ivory, Concrete, Location Red and After Hours. Install Inter and DejaVu Sans Mono for preferred typography.

For synthetic residents, use make placeville-life and open dist/life/index.html. The separate example shares the historical town plan. See examples/placeville-life/README.md for the household affected by the 2022 conversion.
