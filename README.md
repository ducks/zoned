# Zoned

**Terraform for the meatspace.**<br>
Deterministic cities. Nondeterministic people.

Zoned is a Rust library and command-line tool for building cities from TOML. Describe a town, generate its streets and buildings, then replay its history to see how a planning decision changes someone's life.

<img src="docs/maps/placeville-1890.svg" width="49%" alt="Placeville in 1890, two buildings beside the railway"> <img src="docs/maps/placeville-2026.svg" width="49%" alt="Placeville in 2026, ten districts around General Purpose Circle">

*Placeville, 1890 and 2026. Same scale, 137 years of municipal decisions.*

**Try it locally** — Run `make placeville-life` and open dist/life/index.html in your browser.

## What happened to Margaret's house?

In 1975, Margaret Holloway lives in Garden Terrace. Her walk to work at Mainline Coffee takes **10 minutes and 31 seconds**.

In 2022, the town approves a change of use.

~~~toml
[[events]]
id = "reuse-home"
year = 2022
[events.action]
type = "building.change_use"
building = "garden:block:3:0:lot:1:0:home"
use = "commercial"
~~~

That's Margaret's building. Seven people live in her household. Zoned checks the vacant homes and finds none large enough for all seven. The following year, Circle Market moves into their former home.

The event says nothing about Margaret. Zoned connects the building to its occupants, checks the available housing, and records why the household could not relocate.

## Explore Placeville

Use Rust via rustup and GNU Make, or run `nix develop` inside the checkout before the Make step.

~~~sh
git clone https://github.com/ducks/zoned.git
cd zoned
make placeville-life
~~~

The first build downloads dependencies. After that, the simulation and atlas work offline.

**Open dist/life/index.html in a browser.** Search for Margaret, move the slider to 1975, and follow her walk to work. Advance to 2022 and select the displacement layer. No server required.

To see the records behind the map, run these commands from the repository root.

~~~sh
z=target/release/zoned
p=examples/placeville-life

"$z" -C "$p" inspect citizen margaret-holloway --year 1975
"$z" -C "$p" history margaret-holloway
"$z" -C "$p" impact --event reuse-home --json
"$z" -C "$p" replay --verify
~~~

In the impact report, `linked` identifies the displacement of `mill-family`. The annual totals include a second household displaced for a different reason.

## What if the town built bigger homes?

By 2026 Placeville has **556 residents, 109 vacant units and 14 households without a home**. Those households are too large for the available units.

~~~sh
make scenarios
~~~

The experiments compare independent versions of Placeville at the end of 2026.

| Change | What the model records |
| --- | --- |
| Add 27 units, including larger homes | All 14 unhoused households find accommodation |
| Close Circle Market | 12 workers lose jobs. Of 97 households that preferred it, 93 find another store and four lose access |
| Demolish an occupied cottage | Four residents move together into a replacement home |
| Close Hill Steps during railway works | 59 households lose grocery access |

Open dist/scenarios/housing-impact.json for the before and after counts and affected IDs. The experiment files and walkthrough are in examples/placeville-life/README.md.

## Can a household afford its preferred store?

In the Commerce example, three residents have 560,000 cents left after other annual expenses. Their preferred store charges 630,000. They spend 510,000 at Depot Cooperative instead.

~~~sh
make placeville-commerce commerce-scenarios
target/release/zoned -C examples/placeville-commerce inspect household house:citizen:1929:24 --year 2026
~~~

Open dist/commerce/index.html and select Grocery purchases. Follow the household to the store, then compare the [four experiments](examples/placeville-commerce/README.md). A cheaper basket brings one family back to Circle Market. Closing the market leaves nine fewer households buying groceries.

## Build your own town

You can start with just a street plan. Population and history are optional.

~~~sh
make build
target/debug/zoned init my-town
target/debug/zoned -C my-town build
~~~

Open my-town/.zoned/build/map.svg. Edit a street in my-town/Zoned.toml, run the build command again, and compare the map. When you're ready to keep a baseline, `plan` previews changes and `apply` accepts a reviewed plan locally.

## How it works

- **Space.** Zoned generates rectangular blocks, parcels and buildings. It splits walkable streets at connected intersections and measures routes along the network.
- **Time.** An annual event log records construction, demolition, business moves and policy changes. Query any committed year or replay the archive to verify its fingerprint.
- **Life.** Synthetic residents compete for finite homes and jobs. Their preferences influence which destinations they choose. Seeded decisions and recorded outcomes make a run reproducible.
- **Commerce.** An optional annual statement follows wages into household budgets and grocery sales. Each store accounts for payroll, supplies and fixed costs.

Placeville is fictional. The results describe the assumptions in its configuration. They do not predict real behavior or establish regulatory compliance.

## Field guide

| I want to… | Start here |
| --- | --- |
| Write a town plan | docs/configuration.md |
| Find a command or understand local state | docs/cli.md |
| Move a grocery store on a separate, static town plan | examples/placeville/README.md |
| Author events and replay a century | docs/placeville-history.md and docs/events.md |
| Add residents or understand the census | docs/population.md |
| Configure groceries, costs and affordability | [Commerce model 1](docs/milestones/03-commerce.md) |
| Check what the model leaves out | docs/limitations.md |
| Embed or extend the Rust library | docs/architecture.md and CONTRIBUTING.md |

Run `make help` for development targets and `make check` for formatting, linting and tests.

## License

The repository is public. An open-source license has yet to be selected.
