use crate::*;
use std::fmt::Write;
pub fn svg(c: &City) -> String {
    let Rect {
        min: Point(x, y),
        max: Point(r, t),
    } = c.boundary;
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {} {} {}"><rect x="{x}" y="{}" width="100%" height="100%" fill="#14242B"/><g transform="scale(1,-1)">"##,
        -t,
        r - x,
        t - y,
        -t
    );
    for (id, e) in &c.entities {
        match e{
 Entity::Street(s)=>write!(out,r##"<path id="s-{id}" d="M{} {} L{} {}" fill="none" stroke="#F2EFE5" stroke-width="6000"/>"##,s.from.0,s.from.1,s.to.0,s.to.1),
 Entity::Plaza(p)=>write!(out,r##"<circle id="p-{id}" cx="{}" cy="{}" r="{}" fill="#C74530"/>"##,p.center.0,p.center.1,p.radius)
 }.unwrap()
    }
    out + "</g></svg>\n"
}
