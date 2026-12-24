//! A north-up survey sheet. Only this module converts coordinates to screen space.
use crate::*;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Default)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}
const SLATE: &str = "#233E4B";
const NIGHT: &str = "#14242B";
const PAPER: &str = "#F2EFE5";
const STONE: &str = "#D4D1C8";
const RED: &str = "#C74530";

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
pub struct View {
    center: Point,
    scale: f64,
}
impl View {
    pub fn new(b: Rect) -> Self {
        let w = b.max.0 - b.min.0;
        let h = b.max.1 - b.min.1;
        Self {
            center: Point(b.min.0 + w / 2, b.min.1 + h / 2),
            scale: (1152. / w as f64).min(850. / h as f64),
        }
    }
    pub fn xy(&self, p: Point) -> (f64, f64) {
        (
            620. + (p.0 - self.center.0) as f64 * self.scale,
            555. - (p.1 - self.center.1) as f64 * self.scale,
        )
    }
    fn rect(&self, r: Rect) -> String {
        let (x, b) = self.xy(r.min);
        let (u, y) = self.xy(r.max);
        format!(
            r#"x="{x:.3}" y="{y:.3}" width="{:.3}" height="{:.3}""#,
            u - x,
            b - y
        )
    }
}
pub fn svg(c: &City) -> String {
    sheet(c, Theme::Dark)
}
fn marker(x: f64, y: f64, n: usize) -> String {
    format!(
        r#"<g transform="translate({x:.2} {y:.2})"><circle r="15" fill="{RED}" stroke="{PAPER}" stroke-width="2"/><text y="5" text-anchor="middle" fill="{PAPER}" font-size="15" font-weight="700">{n}</text></g>"#
    )
}
pub fn sheet(c: &City, theme: Theme) -> String {
    draw(c, theme, None)
}
pub fn historical(c: &City, theme: Theme, year: simulation::Year) -> String {
    draw(c, theme, Some(year))
}
fn draw(c: &City, theme: Theme, year: Option<simulation::Year>) -> String {
    let (paper, ink, field, roof, path) = match theme {
        Theme::Dark => (NIGHT, PAPER, SLATE, STONE, NIGHT),
        Theme::Light => (PAPER, NIGHT, STONE, SLATE, PAPER),
    };
    let v = View::new(c.boundary);
    let frame = v.rect(c.boundary);
    let name = escape(&c.city.name);
    let businesses: Vec<_> = c
        .entities
        .values()
        .filter_map(|e| {
            if let Entity::Business(b) = e {
                Some(b)
            } else {
                None
            }
        })
        .collect();
    let spacing = if year.is_some() { 45 } else { 70 };
    let height = 1040.max(590 + businesses.len() * spacing);
    let date = year.map_or(String::new(), |y| format!(" · {y}"));
    let survey = year.map_or("01".into(), |y| y.to_string());
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 {height}" width="1600" height="{height}" fill="{ink}" font-family="Inter, DejaVu Sans, sans-serif">
<title>{name} · Municipal survey{date}</title>
<style>.mono{{font-family:DejaVu Sans Mono,monospace;font-size:16px;letter-spacing:1.5px}}.label{{font-size:16px;font-weight:700;paint-order:stroke;stroke:{paper};stroke-width:5;stroke-linejoin:round}}</style>
<defs><clipPath id="extent"><rect {frame}/></clipPath></defs>
<rect width="1600" height="{height}" fill="{paper}"/>
<g id="heading">
<text x="43" y="86" font-size="68" font-weight="700" letter-spacing="-3">{name}</text>
<text x="1194" y="62" text-anchor="end" class="mono">MUNICIPAL SURVEY   /   {survey}</text>
<text x="1194" y="88" opacity=".75" text-anchor="end" class="mono">LOCAL GRID   ·   METERS</text>
<path d="M1238 49H1556" stroke="{RED}" stroke-width="6"/>
<text x="1238" y="89" class="mono">ZONED   /   FIELD INDEX</text></g>
<g clip-path="url(#extent)"><rect {frame} fill="{field}"/>
"#
    );
    for layer in [
        "districts",
        "blocks",
        "parcels",
        "buildings",
        "railway",
        "streets",
        "public-spaces",
    ] {
        if layer == "districts" && year.is_none() {
            continue;
        }
        writeln!(out, r#"<g id="{layer}">"#).unwrap();
        for (id, e) in &c.entities {
            let result = match (layer, e) {
                ("districts", Entity::District(d)) => {
                    let color = match d.zoning {
                        Some(simulation::Zone::Industrial) => RED,
                        Some(simulation::Zone::Commercial) => "#DAA856",
                        Some(simulation::Zone::MixedUse) => "#49A69A",
                        _ => field,
                    };
                    writeln!(
                        out,
                        r#"<rect id="district-{id}" {} fill="{color}" opacity=".38"><title>{} · {:?}</title></rect>"#,
                        v.rect(d.area()),
                        escape(&d.name),
                        d.zoning
                    )
                }
                (
                    "buildings",
                    Entity::Building {
                        bounds,
                        profile: Some(p),
                        ..
                    },
                ) if p.usage != simulation::Use::Residential => writeln!(
                    out,
                    r#"<rect id="home-{id}" {} fill="{RED}"><title>{}</title></rect>"#,
                    v.rect(*bounds),
                    escape(&p.name)
                ),
                ("blocks", Entity::Block { bounds, .. }) => writeln!(
                    out,
                    r#"<rect id="block-{id}" {} fill="{paper}" opacity=".32"/>"#,
                    v.rect(*bounds)
                ),
                ("parcels", Entity::Parcel { bounds, .. }) => writeln!(
                    out,
                    r#"<rect id="lot-{id}" {} fill="none" stroke="{ink}" stroke-opacity=".45" stroke-width=".8"/>"#,
                    v.rect(*bounds)
                ),
                ("buildings", Entity::Building { bounds, .. }) => writeln!(
                    out,
                    r#"<rect id="home-{id}" {} fill="{roof}"/>"#,
                    v.rect(*bounds)
                ),
                ("railway" | "streets", Entity::Street(s))
                    if (s.kind == Kind::Railway) == (layer == "railway") =>
                {
                    let (x, y) = v.xy(s.from);
                    let (u, b) = v.xy(s.to);
                    let line = format!(r#"d="M{x:.3} {y:.3} L{u:.3} {b:.3}""#);
                    write!(
                        out,
                        r#"<g id="way-{id}"><title>{}</title>"#,
                        escape(&s.name)
                    )
                    .unwrap();
                    if s.kind == Kind::Railway {
                        write!(out,r#"<path {line} stroke="{ink}" stroke-width="7"/><path {line} stroke="{field}" stroke-width="4" stroke-dasharray="10 4"/>"#).unwrap()
                    } else if s.generated_by.is_some() {
                        write!(
                            out,
                            r#"<path {line} stroke="{path}" stroke-width="{:.2}"/>"#,
                            v.scale * 5500.
                        )
                        .unwrap()
                    } else {
                        let width = 10000. * v.scale;
                        write!(out,r#"<path {line} stroke="{paper}" stroke-width="{width:.3}"/><path {line} stroke="{ink}" stroke-width="{:.3}"/>"#,width*0.68).unwrap();
                        if s.kind == Kind::TransitBoulevard {
                            write!(
                                out,
                                r#"<path {line} stroke="{RED}" stroke-width="{:.3}"/>"#,
                                width * 0.4
                            )
                            .unwrap()
                        }
                    }
                    writeln!(out, "</g>")
                }
                ("public-spaces", Entity::Plaza(p)) => {
                    let (x, y) = v.xy(p.center);
                    let r = p.radius as f64 * v.scale;
                    writeln!(
                        out,
                        r#"<g id="space-{id}" transform="translate({x:.3} {y:.3})"><title>{}</title><circle r="{r:.3}" fill="{paper}" stroke="{ink}" stroke-width="2"/><circle r="{:.3}" fill="none" stroke="{RED}" stroke-width="3"/><circle r="4" fill="{RED}"/></g>"#,
                        escape(&p.name),
                        r * 0.78
                    )
                }
                _ => continue,
            };
            result.unwrap();
        }
        out.push_str("</g>\n");
    }
    out.push_str("</g>\n<g id=\"labels\">\n");
    for e in c.entities.values() {
        match e {
            Entity::Plaza(p) => {
                let (x, y) = v.xy(p.center);
                writeln!(
                    out,
                    r#"<text x="{x:.2}" y="{:.2}" text-anchor="middle" class="label">{}</text>"#,
                    y + p.radius as f64 * v.scale + 23.,
                    escape(&p.name)
                )
                .unwrap()
            }
            Entity::Street(s) if s.generated_by.is_none() => {
                let (x, y) = v.xy(s.from);
                let (u, b) = v.xy(s.to);
                if year.is_some() && (u - x).hypot(b - y) < s.name.chars().count() as f64 * 16. {
                    continue;
                }
                let angle = (b - y).atan2(u - x).to_degrees();
                let angle = if angle > 90. {
                    angle - 180.
                } else if angle < -90. {
                    angle + 180.
                } else {
                    angle
                };
                let f = if s.kind == Kind::Railway { 0.18 } else { 0.84 };
                writeln!(out,r#"<text transform="translate({:.2} {:.2}) rotate({angle:.3})" y="-11" class="label" text-anchor="middle">{}</text>"#,x+(u-x)*f,y+(b-y)*f,escape(&s.name)).unwrap()
            }
            _ => (),
        }
    }
    out.push_str("</g>\n<g id=\"establishments\">\n");
    for (i, b) in businesses.iter().enumerate() {
        let (x, y) = v.xy(b.at);
        let line = if year.is_some() {
            144 + i * spacing
        } else {
            166 + i * spacing
        };
        let mut pin = marker(x, y, i + 1);
        if year.is_some() {
            let index = businesses[..i]
                .iter()
                .filter(|other| other.at == b.at)
                .count();
            pin = format!(
                r#"<g transform="translate({x:.2} {:.2}) scale(.78)">{}</g>"#,
                y + index as f64 * 25.,
                marker(0., 0., i + 1)
            );
        }
        let address = if let Some(a) = &b.address {
            a.as_str()
        } else if let Some(Entity::Building {
            profile: Some(p), ..
        }) = b.building.as_ref().and_then(|id| c.entities.get(id))
        {
            &p.name
        } else if let Entity::Street(s) = &c.entities[&b.street] {
            &s.name
        } else {
            ""
        };
        writeln!(out,r#"<g id="business-{}">{}{}<text x="1284" y="{line}" font-size="19" font-weight="700">{}</text><text x="1284" y="{}" font-size="16" opacity=".78">{}</text></g>"#,b.id,pin,marker(1253.,line as f64,i+1),escape(&b.name),line+if year.is_some(){19}else{24},escape(address)).unwrap();
    }
    let y = height - 438;
    if year.is_some() {
        writeln!(out,r#"<g id="other-uses" transform="translate(1238 {})"><rect width="34" height="16" fill="{RED}"/><text x="56" y="14" font-size="18">Nonresidential</text></g>"#,y+251).unwrap();
    }
    let meters = [
        0.1, 0.2, 0.5, 1., 2., 5., 10., 20., 50., 100., 200., 500., 1000., 2000., 5000., 10000.,
        20000., 50000.,
    ]
    .into_iter()
    .rev()
    .find(|&n| n * 1000. * v.scale <= 190.)
    .unwrap_or(0.1);
    let bar = meters * 1000. * v.scale;
    writeln!(out,r#"</g>
<g id="legend" transform="translate(1238 {y})">
<path d="M0 0H318 M0 241H318" stroke="{ink}" opacity=".55"/>
<text y="40" class="mono">MAP KEY</text>
<rect y="67" width="34" height="19" fill="{roof}"/><text x="56" y="83" font-size="18">Residential footprint</text>
<rect y="110" width="34" height="19" fill="none" stroke="{ink}"/><text x="56" y="126" font-size="18">Parcel</text>
<path d="M0 163H34" stroke="{RED}" stroke-width="5"/><text x="56" y="169" font-size="18">Transit boulevard</text>
<circle cx="17" cy="206" r="11" fill="none" stroke="{RED}" stroke-width="3"/><text x="56" y="212" font-size="18">Public plaza</text>
<path d="M1 300v14h{bar:.3}v-14" fill="none" stroke="{ink}" stroke-width="3"/>
<text y="343" class="mono">0</text><text x="{bar:.3}" y="343" text-anchor="end" class="mono">{meters} m</text>
<text x="286" y="284" text-anchor="middle" class="mono">N</text><path d="M286 296l-13 44 13-9 13 9Z"/>
<text y="395" class="mono" opacity=".8">SEED   {}</text></g></svg>"#,c.city.seed).unwrap();
    out
}
