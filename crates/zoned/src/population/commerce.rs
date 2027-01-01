//! Annual grocery settlement. The journal carries changed statements, never a second clock.
use super::*;
pub const MODEL: u16 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub outside_income_per_resident_cents: u32,
    pub other_cost_per_resident_cents: u32,
    #[serde(default)]
    pub grocers: BTreeMap<Id, Quote>,
    #[serde(default)]
    pub policies: Vec<Limit>,
}
impl Spec {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.grocers.values().any(|q| q.basket_cents == 0)
            || self
                .policies
                .iter()
                .any(|p| p.kind != Metric::UnaffordableHouseholds)
        {
            return Err(Invalid(
                "expected positive basket price and unaffordable_households policy".into(),
            ));
        }
        Ok(())
    }
    pub(crate) fn check_targets(
        &self,
        known: &BTreeSet<&Id>,
        required: &BTreeSet<&Id>,
    ) -> Result<()> {
        for id in self.grocers.keys() {
            if !known.contains(id) {
                return Err(Invalid(format!("unknown grocery provider {id}")));
            }
        }
        for id in required {
            if !self.grocers.contains_key(*id) {
                return Err(Invalid(format!("missing grocery quote for {id}")));
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quote {
    pub basket_cents: u32,
    pub unit_cost_cents: u32,
    pub fixed_cost_cents: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Budget {
    pub residents: u64,
    pub wages_cents: u64,
    pub outside_income_cents: u64,
    pub paid_cents: u64,
    pub unpaid_cents: u64,
    pub budget_cents: u64,
    pub preferred_total_cents: Option<u64>,
    pub store: Option<Id>,
    pub seconds: Option<i64>,
    pub spend_cents: u64,
    pub unspent_cents: u64,
    pub reason: String,
    pub cheapest: Option<Id>,
    pub cheapest_total_cents: Option<u64>,
    pub shortfall_cents: Option<u64>,
    pub affordable: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grocer {
    pub quote: Quote,
    pub mixed: bool,
    pub baskets: u64,
    pub sales_cents: u64,
    pub supply_cents: u64,
    pub result_cents: i64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Accounts {
    pub model: u16,
    pub outside_income_per_resident_cents: u32,
    pub other_cost_per_resident_cents: u32,
    #[serde(deserialize_with = "postings")]
    pub households: BTreeMap<Id, Budget>,
    #[serde(deserialize_with = "postings")]
    pub payroll: BTreeMap<Id, u64>,
    #[serde(deserialize_with = "postings")]
    pub grocers: BTreeMap<Id, Grocer>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    removed_households: Vec<Id>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    removed_employers: Vec<Id>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    removed_grocers: Vec<Id>,
}

// serde's ordinary map decoder silently overwrites duplicate JSON keys.
fn postings<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> std::result::Result<BTreeMap<Id, T>, D::Error> {
    struct Unique<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Unique<T> {
        type Value = BTreeMap<Id, T>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("one Commerce posting per ID")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            let mut rows = BTreeMap::new();
            while let Some((id, row)) = map.next_entry()? {
                if rows.insert(id, row).is_some() {
                    return Err(serde::de::Error::custom("duplicate Commerce posting"));
                }
            }
            Ok(rows)
        }
    }
    d.deserialize_map(Unique(std::marker::PhantomData))
}

fn invalid() -> Error {
    Invalid("invalid Commerce version, posting or reconciliation".into())
}
fn cents(n: u128) -> Result<u64> {
    n.try_into().map_err(|_| invalid())
}
fn cost(count: u64, price: u32) -> Result<u64> {
    cents(u128::from(count) * u128::from(price))
}

// Every resident contributes at most one u32 wage and one u32 outside payment.
// The Life cap of 250000 keeps all household and town flows within u64.
fn income(p: &State, h: &Household, outside: u32, other: u32) -> Result<Budget> {
    let n = h.members.len() as u64;
    let mut wages = 0u128;
    for id in &h.members {
        if let Some(job) = &p.citizens[id].job.destination {
            wages += u128::from(p.frame.jobs.get(job).ok_or_else(invalid)?.annual_cents);
        }
    }
    let external = cost(n, outside)?;
    let total = cents(wages + u128::from(external))?;
    let due = cost(n, other)?;
    let paid = total.min(due);
    Ok(Budget {
        residents: n,
        wages_cents: cents(wages)?,
        outside_income_cents: external,
        paid_cents: paid,
        unpaid_cents: due - paid,
        budget_cents: total - paid,
        preferred_total_cents: None,
        store: None,
        seconds: None,
        spend_cents: 0,
        unspent_cents: total - paid,
        reason: h.grocery.reason.clone(),
        cheapest: None,
        cheapest_total_cents: None,
        shortfall_cents: None,
        affordable: 0,
    })
}
pub(super) fn settle(
    c: &City,
    p: &State,
    s: &Spec,
    stores: &BTreeMap<Id, Jobs>,
    mut select: impl FnMut(&Id, &Household, &mut dyn FnMut(&Id) -> bool) -> Choice,
) -> Result<Accounts> {
    let mut households = BTreeMap::new();
    for id in stores.keys() {
        if !s.grocers.contains_key(id) {
            return Err(Invalid(format!("missing grocery quote for {id}")));
        }
    }
    for (id, h) in p.active() {
        let mut b = income(
            p,
            h,
            s.outside_income_per_resident_cents,
            s.other_cost_per_resident_cents,
        )?;
        if let Some(preferred) = &h.grocery.destination {
            b.preferred_total_cents = Some(cost(b.residents, s.grocers[preferred].basket_cents)?);
            let mut cheapest = None;
            let choice = select(id, h, &mut |k| {
                let price = s.grocers[k].basket_cents;
                if cheapest.as_ref().is_none_or(|(v, _)| price < *v) {
                    cheapest = Some((price, k.clone()));
                }
                let fits =
                    u128::from(price) * u128::from(b.residents) <= u128::from(b.budget_cents);
                b.affordable += u32::from(fits);
                fits
            });
            if let Some(store) = choice.destination {
                b.spend_cents = cost(b.residents, s.grocers[&store].basket_cents)?;
                b.unspent_cents -= b.spend_cents;
                b.reason = if store == *preferred {
                    "preferred"
                } else {
                    "fallback"
                }
                .into();
                b.store = Some(store);
                b.seconds = choice.seconds;
            } else {
                let (price, k) = cheapest.ok_or_else(invalid)?;
                b.cheapest = Some(k);
                let minimum = cost(b.residents, price)?;
                b.cheapest_total_cents = Some(minimum);
                b.shortfall_cents = Some(minimum - b.budget_cents);
                b.reason = "unaffordable".into();
            }
        }
        households.insert(id.clone(), b);
    }
    let payroll = payroll(p)?;
    let grocers = statements(c, &households, &payroll, |id| s.grocers.get(id).copied())?;
    Ok(Accounts {
        model: MODEL,
        outside_income_per_resident_cents: s.outside_income_per_resident_cents,
        other_cost_per_resident_cents: s.other_cost_per_resident_cents,
        households,
        payroll,
        grocers,
        removed_households: vec![],
        removed_employers: vec![],
        removed_grocers: vec![],
    })
}
fn payroll(p: &State) -> Result<BTreeMap<Id, u64>> {
    let mut rows: BTreeMap<_, _> = p.frame.jobs.keys().map(|id| (id.clone(), 0u64)).collect();
    for (_, x) in p.residents() {
        if let Some(id) = &x.job.destination {
            let value = rows.get_mut(id).ok_or_else(invalid)?;
            *value = value
                .checked_add(p.frame.jobs[id].annual_cents.into())
                .ok_or_else(invalid)?;
        }
    }
    Ok(rows)
}
fn statements(
    c: &City,
    homes: &BTreeMap<Id, Budget>,
    pay: &BTreeMap<Id, u64>,
    quote: impl Fn(&Id) -> Option<Quote>,
) -> Result<BTreeMap<Id, Grocer>> {
    let mut rows = BTreeMap::new();
    for (id, e) in &c.entities {
        if let Entity::Business(b) = e
            && b.services.iter().any(|s| s.0 == "grocery")
        {
            let quote = quote(id)
                .filter(|q| q.basket_cents > 0)
                .ok_or_else(invalid)?;
            rows.insert(
                id.clone(),
                Grocer {
                    quote,
                    mixed: b.services.len() > 1,
                    baskets: 0,
                    sales_cents: 0,
                    supply_cents: 0,
                    result_cents: 0,
                },
            );
        }
    }
    for b in homes.values() {
        if let Some(id) = &b.store {
            let g = rows.get_mut(id).ok_or_else(invalid)?;
            g.baskets = g.baskets.checked_add(b.residents).ok_or_else(invalid)?;
        }
    }
    for (id, g) in &mut rows {
        g.sales_cents = cost(g.baskets, g.quote.basket_cents)?;
        g.supply_cents = cost(g.baskets, g.quote.unit_cost_cents)?;
        let result = i128::from(g.sales_cents)
            - i128::from(g.supply_cents)
            - i128::from(g.quote.fixed_cost_cents)
            - i128::from(*pay.get(id).unwrap_or(&0));
        g.result_cents = result.try_into().map_err(|_| invalid())?;
    }
    Ok(rows)
}

fn changes<T: PartialEq>(rows: &mut BTreeMap<Id, T>, old: &BTreeMap<Id, T>) -> Vec<Id> {
    let removed = old
        .keys()
        .filter(|id| !rows.contains_key(*id))
        .cloned()
        .collect();
    rows.retain(|id, v| old.get(id) != Some(v));
    removed
}
fn valid_removals<T>(rows: &BTreeMap<Id, T>, updates: &BTreeMap<Id, T>, removed: &[Id]) -> bool {
    removed.windows(2).all(|pair| pair[0] < pair[1])
        && removed
            .iter()
            .all(|id| rows.contains_key(id) && !updates.contains_key(id))
}
fn apply<T: Clone>(rows: &mut BTreeMap<Id, T>, updates: &BTreeMap<Id, T>, removed: &[Id]) {
    for id in removed {
        rows.remove(id);
    }
    rows.extend(updates.clone());
}
impl Accounts {
    pub(super) fn check_initial(&self) -> Result<()> {
        if self.model != MODEL
            || !self.removed_households.is_empty()
            || !self.removed_employers.is_empty()
            || !self.removed_grocers.is_empty()
        {
            return Err(invalid());
        }
        Ok(())
    }
    pub(super) fn sparsify(&mut self, old: &Self) {
        self.removed_households = changes(&mut self.households, &old.households);
        self.removed_employers = changes(&mut self.payroll, &old.payroll);
        self.removed_grocers = changes(&mut self.grocers, &old.grocers);
    }
    pub(super) fn merge(&mut self, d: &Self) -> Result<()> {
        if d.model != MODEL
            || !valid_removals(&self.households, &d.households, &d.removed_households)
            || !valid_removals(&self.payroll, &d.payroll, &d.removed_employers)
            || !valid_removals(&self.grocers, &d.grocers, &d.removed_grocers)
            || d.outside_income_per_resident_cents != self.outside_income_per_resident_cents
            || d.other_cost_per_resident_cents != self.other_cost_per_resident_cents
            || d.grocers
                .iter()
                .any(|(id, g)| self.grocers.get(id).is_some_and(|old| old.quote != g.quote))
        {
            return Err(invalid());
        }
        apply(&mut self.households, &d.households, &d.removed_households);
        apply(&mut self.payroll, &d.payroll, &d.removed_employers);
        apply(&mut self.grocers, &d.grocers, &d.removed_grocers);
        Ok(())
    }
    pub(super) fn verify(
        &self,
        c: &City,
        p: &State,
        routes: Option<&allocation::Routes<'_>>,
    ) -> Result<()> {
        self.check_initial()?;
        if self.households.len() != p.active().count()
            || payroll(p)? != self.payroll
            || statements(c, &self.households, &self.payroll, |id| {
                self.grocers.get(id).map(|g| g.quote)
            })? != self.grocers
        {
            return Err(invalid());
        }
        for (id, h) in p.active() {
            let b = self.households.get(id).ok_or_else(invalid)?;
            let mut expected = income(
                p,
                h,
                self.outside_income_per_resident_cents,
                self.other_cost_per_resident_cents,
            )?;
            let total = |k: &Id| {
                cost(
                    expected.residents,
                    self.grocers.get(k).ok_or_else(invalid)?.quote.basket_cents,
                )
            };
            if let Some(pref) = &h.grocery.destination {
                let preferred = total(pref)?;
                // A deep audit checks eligibility against the existing Life trees.
                // It never chooses a destination or produces a replacement posting.
                if let Some(routes) = routes {
                    let home = h.home.as_ref().ok_or_else(invalid)?;
                    let pref =
                        allocation::shopping_preferences(h.members.iter().map(|m| &p.citizens[m]));
                    let eligible = |id: &Id| {
                        routes.time(home, id).is_some_and(|seconds| {
                            !pref.strict || seconds <= i64::from(pref.minutes) * 60
                        })
                    };
                    let mut affordable = 0;
                    let mut cheapest = None;
                    for k in self.grocers.keys().filter(|k| eligible(k)) {
                        let amount = total(k)?;
                        affordable += u32::from(amount <= expected.budget_cents);
                        if cheapest.is_none_or(|(v, _)| amount < v) {
                            cheapest = Some((amount, k));
                        }
                    }
                    if b.affordable != affordable
                        || b.store.as_ref().is_some_and(|k| !eligible(k))
                        || (b.store.is_none()
                            && (affordable != 0 || cheapest.map(|(_, k)| k) != b.cheapest.as_ref()))
                    {
                        return Err(invalid());
                    }
                }
                expected.preferred_total_cents = Some(preferred);
                if let Some(store) = &b.store {
                    let amount = total(store)?;
                    if b.affordable == 0
                        || b.affordable > h.grocery.screened.eligible
                        || b.seconds.is_none()
                        || routes.is_some_and(|r| {
                            h.home.as_ref().and_then(|u| r.time(u, store)) != b.seconds
                        })
                        || (preferred <= expected.budget_cents) != (store == pref)
                    {
                        return Err(invalid());
                    }
                    expected.affordable = b.affordable;
                    expected.store = Some(store.clone());
                    expected.seconds = b.seconds;
                    expected.spend_cents = amount;
                    expected.unspent_cents = expected
                        .budget_cents
                        .checked_sub(amount)
                        .ok_or_else(invalid)?;
                    expected.reason = if store == pref {
                        "preferred"
                    } else {
                        "fallback"
                    }
                    .into();
                } else {
                    let price = total(b.cheapest.as_ref().ok_or_else(invalid)?)?;
                    if price > preferred || price <= expected.budget_cents {
                        return Err(invalid());
                    }
                    expected.reason = "unaffordable".into();
                    expected.cheapest = b.cheapest.clone();
                    expected.cheapest_total_cents = Some(price);
                    expected.shortfall_cents = Some(price - expected.budget_cents);
                }
            }
            if *b != expected {
                return Err(invalid());
            }
        }
        let r = self.report(p.frame.year);
        if r.wages != r.payroll
            || r.sales != r.spend
            || r.baskets + r.unmet_residents != r.residents
            || r.households != r.buying + r.no_access + r.unaffordable
            || r.wages + r.outside_income != r.paid + r.spend + r.unspent
        {
            return Err(invalid());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub year: Year,
    pub model: u16,
    pub units: String,
    pub households: u64,
    pub residents: u64,
    pub buying: u64,
    pub unaffordable: u64,
    pub no_access: u64,
    pub baskets: u64,
    pub unmet_residents: u64,
    pub losses: u64,
    pub wages: u64,
    pub payroll: u64,
    pub non_grocer_payroll: u64,
    pub outside_income: u64,
    pub paid: u64,
    pub unpaid: u64,
    pub unspent: u64,
    pub spend: u64,
    pub sales: u64,
    pub supply: u64,
    pub fixed: u64,
    pub result: i64,
}
impl Accounts {
    pub fn report(&self, year: Year) -> Report {
        let h = self.households.values();
        let g = self.grocers.values();
        Report {
            year,
            model: self.model,
            units: "annual cents".into(),
            households: h.len() as u64,
            residents: h.clone().map(|b| b.residents).sum(),
            buying: h.clone().filter(|b| b.store.is_some()).count() as u64,
            unaffordable: h.clone().filter(|b| b.reason == "unaffordable").count() as u64,
            no_access: h
                .clone()
                .filter(|b| b.preferred_total_cents.is_none())
                .count() as u64,
            baskets: g.clone().map(|v| v.baskets).sum(),
            unmet_residents: h
                .clone()
                .filter(|b| b.store.is_none())
                .map(|b| b.residents)
                .sum(),
            losses: g.clone().filter(|v| v.result_cents < 0).count() as u64,
            wages: h.clone().map(|b| b.wages_cents).sum(),
            payroll: self.payroll.values().sum(),
            non_grocer_payroll: self
                .payroll
                .iter()
                .filter(|(id, _)| !self.grocers.contains_key(*id))
                .map(|(_, v)| v)
                .sum(),
            outside_income: h.clone().map(|b| b.outside_income_cents).sum(),
            paid: h.clone().map(|b| b.paid_cents).sum(),
            unpaid: h.clone().map(|b| b.unpaid_cents).sum(),
            unspent: h.clone().map(|b| b.unspent_cents).sum(),
            spend: h.map(|b| b.spend_cents).sum(),
            sales: g.clone().map(|v| v.sales_cents).sum(),
            supply: g.clone().map(|v| v.supply_cents).sum(),
            fixed: g.clone().map(|v| u64::from(v.quote.fixed_cost_cents)).sum(),
            result: g.map(|v| v.result_cents).sum(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Impact {
    pub before: Option<Report>,
    pub after: Option<Report>,
    pub changed_buyers: Vec<Id>,
    pub gained_purchase: Vec<Id>,
    pub lost_purchase: Vec<Id>,
    pub changed_wages: Vec<Id>,
    pub lost_sales: BTreeMap<Id, u64>,
    pub closed: Vec<Id>,
    pub entered_loss: Vec<Id>,
    pub left_loss: Vec<Id>,
}
pub(super) fn impact(before: Option<&State>, after: Option<&State>) -> Option<Impact> {
    let report = |p: &State| p.commerce.as_ref().map(|a| a.report(p.frame.year));
    let mut out = Impact {
        before: before.and_then(report),
        after: after.and_then(report),
        ..Default::default()
    };
    if out.before.is_none() && out.after.is_none() {
        return None;
    }
    if let (Some(a), Some(b)) = (
        before.and_then(|p| p.commerce.as_ref()),
        after.and_then(|p| p.commerce.as_ref()),
    ) {
        for (id, old) in &a.households {
            if let Some(new) = b.households.get(id) {
                if old.wages_cents != new.wages_cents {
                    out.changed_wages.push(id.clone())
                }
                if old.store != new.store {
                    out.changed_buyers.push(id.clone());
                    if new.store.is_none() {
                        out.lost_purchase.push(id.clone())
                    }
                    if old.store.is_none() {
                        out.gained_purchase.push(id.clone())
                    }
                }
            }
        }
        for (id, old) in &a.grocers {
            let new = b.grocers.get(id);
            let sales = new.map_or(0, |g| g.sales_cents);
            if sales < old.sales_cents {
                out.lost_sales.insert(id.clone(), old.sales_cents - sales);
            }
            match new {
                None => out.closed.push(id.clone()),
                Some(g) if old.result_cents < 0 && g.result_cents >= 0 => {
                    out.left_loss.push(id.clone())
                }
                Some(g) if old.result_cents >= 0 && g.result_cents < 0 => {
                    out.entered_loss.push(id.clone())
                }
                _ => (),
            }
        }
    }
    Some(out)
}
