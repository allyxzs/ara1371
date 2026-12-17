use ara1371::grafico::chart_svg;
use ara1371::json::{budget_of, parse_stories};
use ara1371::nucleo::{demo_stories, plan, summary_json};
use ara1371::web::PAGE;
const KEYS: &[&str] = &["fictional", "ethics", "metrics", "warnings", "tryTitle", "demoBtn", "waiting", "ok", "err", "limits", "footer", "title", "subtitle", "slogan", "heroTitle", "heroText", "tryHint", "run", "itemsTitle", "m_planned", "m_minutes_used", "m_held_back", "m_themes", "w_consent_not_granted", "w_missing_credit", "w_over_budget", "w_fictional_data"];
#[test] fn demo_route_is_consent_first() {
    let p = plan(&demo_stories(), 120).unwrap();
    assert_eq!(p.stops.len(), 3);
    assert_eq!(p.minutes_used, 105);
    assert!(p.stops.iter().all(|s| s.consent == "granted" && !s.credit.is_empty()));
}
#[test] fn pending_and_uncredited_are_held_with_reasons() {
    let p = plan(&demo_stories(), 120).unwrap();
    assert!(p.held.iter().any(|h| h.reason == "consent_not_granted"));
    assert!(p.held.iter().any(|h| h.reason == "missing_credit"));
    assert!(p.held.iter().any(|h| h.reason == "over_budget"));
}
#[test] fn budget_is_respected() {
    let p = plan(&demo_stories(), 40).unwrap();
    assert!(p.minutes_used <= 40);
}
#[test] fn rejects_empty_and_bad_budget() {
    assert!(plan(&[], 120).is_err());
    assert!(plan(&demo_stories(), 0).is_err());
}
#[test] fn parses_example_json() {
    let raw = std::fs::read_to_string("exemplo/roteiro.json").unwrap();
    assert_eq!(budget_of(&raw), 120);
    assert_eq!(parse_stories(&raw).unwrap().len(), 6);
}
#[test] fn summary_json_is_fictional_labelled() {
    let j = summary_json(&plan(&demo_stories(), 120).unwrap());
    assert!(j.contains("\"fictional\":true"));
    assert!(j.contains("fictional example"));
    assert!(j.contains("\"planned\":3"));
}
#[test] fn chart_is_deterministic_svg() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().starts_with("<svg"));
}
#[test] fn page_is_trilingual_with_selector_and_saved_preference() {
    assert!(PAGE.contains("data-lang=\"en\"") && PAGE.contains("data-lang=\"pt\"") && PAGE.contains("data-lang=\"es\""));
    assert!(PAGE.contains("localStorage") && PAGE.contains("ara1371-lang"));
    for k in KEYS {
        let pat = format!("\"{}\":", k);
        assert_eq!(PAGE.matches(&pat).count(), 3, "key {} must exist in en/pt/es", k);
    }
}
#[test] fn readmes_exist_and_link_each_other() {
    let en = std::fs::read_to_string("README.md").unwrap();
    let pt = std::fs::read_to_string("README.pt-BR.md").unwrap();
    let es = std::fs::read_to_string("README.es.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(pt.contains("README.md") && pt.contains("README.es.md"));
    assert!(es.contains("README.md") && es.contains("README.pt-BR.md"));
    assert!(en.contains("assets/demo.gif"));
}
