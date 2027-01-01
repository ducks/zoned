//! Build a static, offline atlas from committed history in a single traversal.
#[path = "atlas/life.rs"]
mod life;
use serde_json::json;
use std::{env, fs, path::PathBuf};
use zoned::{
    render::{Theme, historical},
    simulation::{Archive, Stats},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let root = PathBuf::from(args.next().ok_or("expected project directory")?);
    let out = PathBuf::from(args.next().ok_or("expected output directory")?);
    let h = Archive::open(&root)?;
    fs::create_dir_all(&out)?;
    let mut frames = vec![];
    let mut cursor = 0;
    let mut layer = life::Layer::default();
    let populated = h.timeline().iter().any(|e| e.population.is_some());
    h.series(h.start(),h.current(),if populated{1}else{5},|year,c|{
        let end=h.timeline().partition_point(|e|e.year<=year);
        let batch=&h.timeline()[cursor..end];
        if populated&&year!=h.current()&&!(year.number()-h.start().number()).is_multiple_of(5)&&!batch.iter().any(|e|e.year==year&&e.population.as_ref().is_some_and(|d|d.events.iter().any(|v|v.kind=="displaced"&&!v.cause.is_empty())||d.updates.frame.flow.initial>0)){return Ok(())}
        let file=format!("{}-{year}.svg",c.city.id);
        fs::write(out.join(&file),historical(c,Theme::Dark,year))?;
        fs::write(out.join(format!("light-{file}")),historical(c,Theme::Light,year))?;
        let stats=Stats::measure(year,c);
        let events:Vec<_>=batch.iter().filter(|e|e.population.is_none()).map(|e|format!("{}  {}",e.year,e.summary)).collect();
        let life=layer.frame(c,batch);
        cursor=end;
        frames.push(json!({"year":year,"file":file,"events":events,"buildings":stats.buildings,"businesses":stats.businesses,"districts":stats.districts,"life":life}));
        Ok(())
    })?;
    let commerce = h.timeline().iter().any(|e| {
        e.population
            .as_ref()
            .is_some_and(|d| d.updates.commerce.is_some())
    });
    let extra = |text| if commerce { text } else { "" };
    let template=include_str!("atlas.html")
        .replace("COMMERCE_OPTIONS",extra(r#"<option value="purchases">Grocery purchases</option><option value="results">Grocer results</option>"#))
        .replace("COMMERCE_SEARCH",extra(" options.push(...rows('q').map(([id])=>[id,'Household']));\n"))
        .replace("COMMERCE_LAYER",extra(include_str!("atlas/commerce.js")));
    let data = serde_json::to_string(&frames)?.replace('<', "\\u003c");
    fs::write(
        out.join("index.html"),
        template.replace("FRAMES_JSON", &data),
    )?;
    println!(
        "{} sheets · {}",
        frames.len(),
        out.join("index.html").display()
    );
    Ok(())
}
