//! Build a static, offline atlas from committed history in a single traversal.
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
    h.series(h.start(),h.current(),5,|year,c|{
 let file=format!("{}-{year}.svg",c.city.id);
 fs::write(out.join(&file),historical(c,Theme::Dark,year))?;
 let stats=Stats::measure(year,c);
 let end=h.timeline().partition_point(|e|e.year<=year);
 let events:Vec<_>=h.timeline()[cursor..end].iter().map(|e|format!("{}  {}",e.year,e.summary)).collect();
 cursor=end;
 frames.push(json!({"year":year,"file":file,"events":events,"buildings":stats.buildings,"businesses":stats.businesses,"districts":stats.districts}));
 Ok(())
 })?;
    let data = serde_json::to_string(&frames)?.replace('<', "\\u003c");
    fs::write(
        out.join("index.html"),
        include_str!("atlas.html").replace("FRAMES_JSON", &data),
    )?;
    println!(
        "{} sheets · {}",
        frames.len(),
        out.join("index.html").display()
    );
    Ok(())
}
