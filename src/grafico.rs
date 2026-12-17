//! Deterministic SVG chart: minutes per planned stop (demo route).
use crate::nucleo::{demo_stories, esc, plan};
pub fn chart_svg()->String{
    let p=plan(&demo_stories(),120).unwrap();
    let max=p.stops.iter().map(|s|s.minutes).max().unwrap_or(1) as f64;
    let mut bars=String::new();
    for (i,s) in p.stops.iter().enumerate(){
        let w=(s.minutes as f64/max*520.0) as i64; let y=90+i*64;
        bars.push_str(&format!("<text x=\"40\" y=\"{}\" fill=\"#e8cf9f\" font-size=\"15\">{}</text><rect x=\"40\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"13\" fill=\"#f5b83d\"/><text x=\"{}\" y=\"{}\" fill=\"#fff6e3\" font-size=\"15\" font-weight=\"700\">{} min</text>",
            y, esc(&s.title), y+10, w, 52+w, y+29, s.minutes));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" font-family=\"sans-serif\"><rect width=\"760\" height=\"{}\" rx=\"24\" fill=\"#171006\"/><text x=\"40\" y=\"52\" fill=\"#fff6e3\" font-size=\"24\" font-weight=\"800\">ARA 1371 — route minutes (fictional demo)</text>{}</svg>\n",
        130+p.stops.len()*64, 130+p.stops.len()*64, bars)
}
