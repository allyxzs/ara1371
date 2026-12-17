//! Core: consent-first story-route planning. No real Indigenous vocabulary,
//! peoples or stories live here; demo records are fictional and labelled.
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub struct Story {
    pub id: String, pub title: String, pub community: String, pub theme: String,
    pub minutes: i64, pub consent: String, pub credit: String,
}
#[derive(Clone, Debug)]
pub struct Held { pub story: Story, pub reason: String }
#[derive(Clone, Debug)]
pub struct Plan {
    pub budget: i64, pub stops: Vec<Story>, pub held: Vec<Held>,
    pub minutes_used: i64, pub themes: usize, pub warnings: Vec<String>,
    pub credits: Vec<String>,
}
pub fn demo_stories() -> Vec<Story> {
    let mk = |id:&str,t:&str,c:&str,th:&str,m:i64,cons:&str,cr:&str| Story{
        id:id.into(),title:t.into(),community:c.into(),theme:th.into(),minutes:m,consent:cons.into(),credit:cr.into()};
    vec![
        mk("s1","The River in the Dry Season (fictional example)","Example Community A (fictional)","river",35,"granted","Narrator A (fictional)"),
        mk("s2","Seeds Kept for Planting (fictional example)","Example Community B (fictional)","seasons",30,"granted","Narrator B (fictional)"),
        mk("s3","A Trail Between Villages (fictional example)","Example Community A (fictional)","river",40,"granted","Narrator C (fictional)"),
        mk("s4","Songs for a Celebration (fictional example)","Example Community C (fictional)","celebration",25,"pending","Narrator D (fictional)"),
        mk("s5","Names of Winds (fictional example)","Example Community B (fictional)","seasons",20,"granted",""),
        mk("s6","The Long Rain (fictional example)","Example Community C (fictional)","seasons",45,"granted","Narrator E (fictional)"),
    ]
}
/// Plan a public route. Only stories with consent == "granted" AND a narrator
/// credit may enter; everything else is held back with an explicit reason.
/// Eligible stories are grouped by theme (then shortest first) and fitted
/// greedily into the minute budget; overflow is reported, never hidden.
pub fn plan(stories: &[Story], budget: i64) -> Result<Plan, String> {
    if stories.is_empty() { return Err("no stories provided".into()); }
    if budget <= 0 { return Err("budget_minutes must be positive".into()); }
    let mut eligible: Vec<Story> = Vec::new();
    let mut held: Vec<Held> = Vec::new();
    let mut warnings: Vec<String> = vec!["fictional_data".into()];
    for s in stories {
        if s.minutes <= 0 { return Err(format!("story {} has non-positive minutes", s.id)); }
        if s.consent != "granted" {
            held.push(Held{story:s.clone(),reason:"consent_not_granted".into()});
            if !warnings.contains(&"consent_not_granted".to_string()) { warnings.push("consent_not_granted".into()); }
        } else if s.credit.trim().is_empty() {
            held.push(Held{story:s.clone(),reason:"missing_credit".into()});
            if !warnings.contains(&"missing_credit".to_string()) { warnings.push("missing_credit".into()); }
        } else { eligible.push(s.clone()); }
    }
    eligible.sort_by(|x,y| x.theme.cmp(&y.theme).then(x.minutes.cmp(&y.minutes)).then(x.id.cmp(&y.id)));
    let mut stops = Vec::new(); let mut used = 0i64;
    for s in eligible {
        if used + s.minutes <= budget { used += s.minutes; stops.push(s); }
        else {
            held.push(Held{story:s,reason:"over_budget".into()});
            if !warnings.contains(&"over_budget".to_string()) { warnings.push("over_budget".into()); }
        }
    }
    let themes: BTreeSet<&str> = stops.iter().map(|s| s.theme.as_str()).collect();
    let credits: Vec<String> = stops.iter().map(|s| format!("{} — {}", s.title, s.credit)).collect();
    Ok(Plan{budget, themes: themes.len(), stops, held, minutes_used: used, warnings, credits})
}
pub fn esc(s:&str)->String{ s.replace('\\',"\\\\").replace('"',"\\\"") }
pub fn summary_json(p:&Plan)->String{
    let items: Vec<String> = p.stops.iter().map(|s| format!(
        "{{\"title\":\"{}\",\"meta\":\"{} · {} · credit: {}\",\"badge\":\"{} min\"}}",
        esc(&s.title), esc(&s.community), esc(&s.theme), esc(&s.credit), s.minutes)).collect();
    let held: Vec<String> = p.held.iter().map(|h| format!(
        "{{\"id\":\"{}\",\"title\":\"{}\",\"reason\":\"{}\"}}",
        esc(&h.story.id), esc(&h.story.title), h.reason)).collect();
    let warns: Vec<String> = p.warnings.iter().map(|w| format!("\"{}\"",w)).collect();
    let credits: Vec<String> = p.credits.iter().map(|c| format!("\"{}\"",esc(c))).collect();
    format!("{{\"agent\":\"ara1371\",\"fictional\":true,\"budget_minutes\":{},\"metrics\":{{\"planned\":{},\"minutes_used\":{},\"held_back\":{},\"themes\":{}}},\"items\":[{}],\"held_back\":[{}],\"credits\":[{}],\"warnings\":[{}]}}",
        p.budget, p.stops.len(), p.minutes_used, p.held.len(), p.themes,
        items.join(","), held.join(","), credits.join(","), warns.join(","))
}
