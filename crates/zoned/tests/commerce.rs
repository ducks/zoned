use zoned::{
    population::{self, State},
    simulation::*,
    *,
};
const SOURCE: &str = include_str!("../../../examples/two-stores/Zoned.toml");
const CLOCK: &str = "\n[simulation]\nstart_year=2000\nend_year=2005\n";
fn id(v: &str) -> Id {
    Id(v.into())
}
fn state(source: &str) -> State {
    let city = compile(parse(source).unwrap()).unwrap();
    population::verify(&city).unwrap();
    city.population.unwrap()
}
#[test]
fn two_stores() {
    let p = state(SOURCE);
    let a = p.commerce.as_ref().unwrap();
    let r = a.report(p.frame.year);
    assert_eq!(
        (r.wages, r.payroll, r.sales, r.spend, r.unspent, r.baskets),
        (250, 250, 220, 220, 30, 3)
    );
    assert_eq!(a.grocers[&id("market")].result_cents, -100);
    assert_eq!(a.grocers[&id("far")].result_cents, 30);
    let b = &a.households[&id("pair")];
    assert_eq!(b.store, Some(id("far")));
    assert_eq!(b.preferred_total_cents, Some(200));
    assert_eq!(
        p.households[&id("pair")].grocery.destination,
        Some(id("market"))
    );
    let life = state(SOURCE.split("[commerce]").next().unwrap());
    assert_eq!(life.citizens, p.citizens);
    assert_eq!(life.households, p.households);
    let raise = state(&SOURCE.replace("annual_cents=150", "annual_cents=200"));
    assert_eq!(raise.citizens, p.citizens);
    assert_eq!(
        raise.commerce.unwrap().households[&id("pair")].store,
        Some(id("market"))
    );
}
#[test]
fn threshold_shortfall_and_strict_walk() {
    for (price, shortfall) in [(75, None), (76, Some(2))] {
        let p = state(&SOURCE.replace("basket_cents=60", &format!("basket_cents={price}")));
        let a = p.commerce.as_ref().unwrap();
        let pair = &a.households[&id("pair")];
        assert_eq!(pair.shortfall_cents, shortfall);
        assert_eq!(p.stats().findings[0].blocks, shortfall.is_some());
        if shortfall.is_some() {
            assert_eq!(a.grocers[&id("far")].result_cents, -10);
            assert_eq!(p.stats().findings[0].affected, vec![id("pair")]);
        } else {
            assert_eq!(pair.unspent_cents, 0)
        }
    }
    for (minutes, reason, gap) in [(2, "unaffordable", Some(50)), (1, "mandatory_limit", None)] {
        let p = state(&SOURCE.replace(
            "born = 1995",
            &format!("born = 1995\npreferences={{strict=true,minutes={minutes}}}"),
        ));
        let a = p.commerce.unwrap();
        let b = &a.households[&id("pair")];
        assert_eq!(b.reason, reason);
        assert_eq!(b.shortfall_cents, gap);
    }
}
#[test]
fn no_wages_and_large_amounts() {
    let p = state(
        &SOURCE
            .replace("annual_cents=150", "annual_cents=0")
            .replace(
                "other_cost_per_resident_cents = 0",
                "other_cost_per_resident_cents = 4294967295",
            ),
    );
    let a = p.commerce.unwrap();
    assert_eq!(a.households[&id("pair")].unpaid_cents, 8589934590);
    assert_eq!(a.report(p.frame.year).buying, 0);
    let p = state(
        &SOURCE
            .replace("positions=1", "positions=2")
            .replace("born = 1995", "born = 1971"),
    );
    assert_eq!(p.commerce.unwrap().households[&id("pair")].wages_cents, 300);
}
#[test]
fn missing_origins_and_empty_town() {
    let last = include_str!("../../../examples/last-home/Zoned.toml");
    let terms =
        "\n[commerce]\noutside_income_per_resident_cents=0\nother_cost_per_resident_cents=0";
    let p = state(&format!("{last}{terms}"));
    let a = p.commerce.unwrap();
    assert_eq!(a.households[&id("red")].reason, "no_origin");
    assert_eq!(a.households[&id("blue")].reason, "no_provider");
    let empty = state(&format!(
        "{}{terms}",
        last.split("[[population.people]]").next().unwrap()
    ));
    assert_eq!(
        empty.commerce.unwrap().report(empty.frame.year).residents,
        0
    );
}
#[test]
fn validation_and_corruption() {
    for source in [
        SOURCE.replace("basket_cents=60", "basket_cents=0"),
        SOURCE.replace("far = {", "mill = {"),
        SOURCE.replace("fixed_cost_cents", "fixed_cents"),
        SOURCE.replace("kind = \"unaffordable_households\"", "kind = \"vacancy\""),
    ] {
        assert!(parse(&source).and_then(compile).is_err())
    }
    let missing = SOURCE
        .lines()
        .filter(|l| !l.starts_with("far ="))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(Simulation::new(parse(&format!("{missing}{CLOCK}")).unwrap(), vec![]).is_err());
    let city = compile(parse(SOURCE).unwrap()).unwrap();
    for field in ["model", "sales", "payroll", "household", "route"] {
        let mut bad = city.clone();
        let a = bad.population.as_mut().unwrap().commerce.as_mut().unwrap();
        match field {
            "model" => a.model += 1,
            "sales" => a.grocers.get_mut(&id("far")).unwrap().sales_cents += 1,
            "payroll" => *a.payroll.get_mut(&id("market")).unwrap() += 1,
            "route" => a.households.get_mut(&id("pair")).unwrap().seconds = Some(0),
            _ => a.households.get_mut(&id("solo")).unwrap().spend_cents += 1,
        }
        assert!(population::verify(&bad).is_err(), "{field}")
    }
}
#[test]
fn replay_sparse_rows_retirement_merge_exit_and_closure() {
    let source = format!(
        "{}{CLOCK}
[[population.orders]]
year=2002
citizen='sam'
join='new'
[[population.orders]]
year=2003
citizen='sam'
join='solo'
",
        SOURCE
            .replace("born = 1970", "born = 1937")
            .replace("name = \"Lee\"", "name = \"Lee\"\ndeparted=2004")
    );
    let events = parse_events(
        "close",
        "[[events]]\nid='close'\nyear=2005\n[events.action]\ntype='business.close'\nbusiness='far'",
    )
    .unwrap();
    let mut sim = Simulation::new(parse(&source).unwrap(), events).unwrap();
    for year in 2000..=2005 {
        sim.advance_one_year().unwrap();
        let c = sim.state_at(Year::try_from(year).unwrap()).unwrap();
        population::verify(&c).unwrap();
        assert_eq!(snapshot(&c), snapshot(sim.city()));
        let a = c.population.unwrap().commerce.unwrap();
        assert_eq!(a.households.contains_key(&id("new")), year == 2002);
        assert_eq!(a.households.contains_key(&id("pair")), year < 2004);
        assert_eq!(a.grocers.contains_key(&id("far")), year < 2005);
        assert_eq!(a.payroll[&id("market")], if year < 2002 { 150 } else { 0 });
        if year == 2001 {
            let d = sim.timeline().last().unwrap().population.as_ref().unwrap();
            assert!(d.updates.commerce.as_ref().unwrap().households.is_empty());
        }
    }
}

#[test]
fn birth_and_price_ties_are_deterministic() {
    let source = SOURCE
        .replace("at = [-220,0]", "at = [140,0]")
        .replace("basket_cents=60", "basket_cents=100");
    let mut reversed: toml::Value = toml::from_str(&source).unwrap();
    reversed["businesses"].as_array_mut().unwrap().reverse();
    let first = state(&source);
    assert_eq!(first, state(&toml::to_string(&reversed).unwrap()));
    let a = first.commerce.unwrap();
    assert_eq!(a.households[&id("pair")].cheapest, Some(id("far")));
    assert_eq!(a.households[&id("solo")].store, Some(id("far")));
    let mut sim = Simulation::new(
        parse(&format!(
            "{SOURCE}{CLOCK}\n[population.assumptions]\nbirth=1000"
        ))
        .unwrap(),
        vec![],
    )
    .unwrap();
    sim.advance_to("2001".parse().unwrap()).unwrap();
    let p = sim.city().population.as_ref().unwrap();
    let a = p.commerce.as_ref().unwrap();
    assert_eq!(p.frame.flow.births, 2);
    assert_eq!(a.households[&id("pair")].residents, 3);
    assert_eq!(a.households[&id("pair")].shortfall_cents, Some(30));
}

#[test]
fn placeville_accounts_follow_relocation_and_conserve_flows() {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/placeville-commerce");
    let cfg = parse(include_str!(
        "../../../examples/placeville-commerce/Zoned.toml"
    ))
    .unwrap();
    let events = load_schedule(&root, &cfg).unwrap();
    let mut sim = Simulation::new(cfg, events).unwrap();
    sim.advance_to("2026".parse().unwrap()).unwrap();
    let grocer = id("grocer");
    let quote = |year: i32| {
        let c = sim.state_at(year.try_into().unwrap()).unwrap();
        let a = c.population.unwrap().commerce.unwrap();
        a.grocers.get(&grocer).map(|g| g.quote)
    };
    assert_eq!(quote(2018), None);
    assert!(quote(2022).is_some());
    assert_eq!(quote(2022), quote(2023));
    let p = sim.city().population.as_ref().unwrap();
    let r = p.commerce.as_ref().unwrap().report(p.frame.year);
    assert_eq!(
        (r.buying, r.unaffordable, r.no_access, r.sales, r.result),
        (70, 103, 35, 30910000, -89760000)
    );
}

#[test]
fn reject_duplicate_payroll_postings() {
    let accounts = state(SOURCE).commerce.unwrap();
    let payload = serde_json::to_string(&accounts)
        .unwrap()
        .replace("\"payroll\":{", "\"payroll\":{\"market\":1,");
    assert!(serde_json::from_str::<population::commerce::Accounts>(&payload).is_err());
}
