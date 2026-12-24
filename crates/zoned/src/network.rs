//! Exact centerline intersections and undirected walking edges.
use crate::*;
use std::{
    cmp::Reverse,
    collections::{BTreeSet, BinaryHeap},
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Node(pub Point, pub i16);
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Edge {
    pub street: Id,
    pub from: Node,
    pub to: Node,
    pub length_mm: i64,
}

fn delta(a: Point, b: Point) -> Point {
    Point(b.0 - a.0, b.1 - a.1)
}
fn cross(a: Point, b: Point) -> i128 {
    i128::from(a.0) * i128::from(b.1) - i128::from(a.1) * i128::from(b.0)
}
pub(crate) fn on(s: &Street, p: Point) -> bool {
    cross(delta(s.from, s.to), delta(s.from, p)) == 0
        && s.from.min(s.to) <= p
        && p <= s.from.max(s.to)
}
fn intersection(a: &Street, b: &Street) -> Result<Option<Point>> {
    let r = delta(a.from, a.to);
    let s = delta(b.from, b.to);
    let q = delta(a.from, b.from);
    let d = cross(r, s);
    if d == 0 {
        if cross(q, r) != 0 {
            return Ok(None);
        }
        let lo = a.from.min(a.to).max(b.from.min(b.to));
        let hi = a.from.max(a.to).min(b.from.max(b.to));
        if lo < hi {
            return Err(Error::Invalid(format!(
                "{} and {} overlap, split or remove a segment",
                a.id, b.id
            )));
        }
        return Ok((lo == hi).then_some(lo));
    }
    let t = cross(q, s);
    let u = cross(q, r);
    let range = d.min(0)..=d.max(0);
    if !range.contains(&t) || !range.contains(&u) {
        return Ok(None);
    }
    let offset = |v: i64| -> Result<i64> {
        let n = i128::from(v) * t;
        if n % d != 0 {
            return Err(Error::Invalid(format!(
                "{} crosses {} below millimeter precision, adjust endpoints",
                a.id, b.id
            )));
        }
        Ok((n / d) as i64)
    };
    Ok(Some(Point(
        a.from.0 + offset(r.0)?,
        a.from.1 + offset(r.1)?,
    )))
}

pub fn split(streets: &[&Street]) -> Result<Vec<BTreeSet<Point>>> {
    let mut points: Vec<_> = streets
        .iter()
        .map(|s| BTreeSet::from([s.from, s.to]))
        .collect();
    for (i, a) in streets.iter().enumerate() {
        for (j, b) in streets[..i].iter().enumerate() {
            if a.level == b.level
                && let Some(p) = intersection(a, b)?
            {
                points[i].insert(p);
                points[j].insert(p);
            }
        }
    }
    Ok(points)
}

pub fn construct(entities: &BTreeMap<Id, Entity>) -> Result<Vec<Edge>> {
    let mut entrances: BTreeMap<&Id, Vec<Point>> = BTreeMap::new();
    let mut homes: BTreeMap<i64, Vec<Point>> = BTreeMap::new();
    let mut streets = vec![];
    for e in entities.values() {
        match e {
            Entity::Business(b) => entrances.entry(&b.street).or_default().push(b.at),
            Entity::Building { frontage: p, .. } => homes.entry(p.1).or_default().push(*p),
            Entity::Street(s) if s.kind != Kind::Railway => streets.push(s),
            _ => (),
        }
    }
    let points = split(&streets)?;
    let mut edges = vec![];
    for (s, mut cuts) in streets.into_iter().zip(points) {
        if let Some(ps) = entrances.get(&s.id) {
            cuts.extend(ps)
        }
        if s.generated_by.is_some()
            && s.from.1 == s.to.1
            && let Some(ps) = homes.get(&s.from.1)
        {
            cuts.extend(ps.iter().filter(|&&p| on(s, p)));
        }
        for (&a, &b) in cuts.iter().zip(cuts.iter().skip(1)) {
            let Point(x, y) = delta(a, b);
            let sq = x * x + y * y;
            let floor = sq.isqrt();
            edges.push(Edge {
                street: s.id.clone(),
                from: Node(a, s.level),
                to: Node(b, s.level),
                length_mm: floor + i64::from(sq > floor * floor + floor),
            });
        }
    }
    Ok(edges)
}

pub fn distances(edges: &[Edge], sources: impl IntoIterator<Item = Node>) -> BTreeMap<Node, i64> {
    let mut adj = BTreeMap::new();
    for e in edges {
        for (a, b) in [(e.from, e.to), (e.to, e.from)] {
            adj.entry(a).or_insert_with(Vec::new).push((b, e.length_mm));
        }
    }
    let mut best = BTreeMap::new();
    let mut heap = BinaryHeap::new();
    for node in sources {
        best.insert(node, 0);
        heap.push(Reverse((0, node)));
    }
    while let Some(Reverse((d, n))) = heap.pop() {
        if best[&n] != d {
            continue;
        }
        for &(m, cost) in adj.get(&n).into_iter().flatten() {
            let next = d + cost;
            if best.get(&m).is_none_or(|&old| next < old) {
                best.insert(m, next);
                heap.push(Reverse((next, m)));
            }
        }
    }
    best
}
