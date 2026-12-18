use ara1443::grafico::grafico_svg;
use ara1443::nucleo::{analyze, demo, v_baryon, v_observed};
use ara1443::web::{respond, PAGE};
#[test] fn flat_curve_stays_high() { assert!(v_observed(220.0, 30.0) > 215.0); }
#[test] fn baryons_decline() { assert!(v_baryon(160.0, 30.0) < v_baryon(160.0, 5.0)); }
#[test] fn halo_dominates_outskirts() {
    let r = demo();
    assert!(r.halo_fraction_pct > 60.0, "{}", r.halo_fraction_pct);
    assert!(r.dark_to_baryon_ratio > 1.0);
    assert!(r.enclosed_mass_1e10_msun > 10.0);
}
#[test] fn invalid_rejected() {
    assert!(analyze(0.0, 30.0, 160.0).is_err());
    assert!(analyze(220.0, 0.0, 160.0).is_err());
}
#[test] fn grafico_deterministic() { assert_eq!(grafico_svg(), grafico_svg()); }
#[test] fn health_and_demo_api() {
    let (c, _, b) = respond("GET", "/api/health", "");
    assert_eq!(c, 200); assert!(b.contains("\"agente\":\"ara1443\"")); assert!(b.contains("14430"));
    let (c, _, b) = respond("POST", "/api/analyze", "{\"v_flat_km_s\":220,\"radius_kpc\":30,\"baryon_peak_km_s\":160}");
    assert_eq!(c, 200); assert!(b.contains("halo_fraction_pct"));
}
#[test] fn trilingual_page() {
    for k in ["title","subtitle","hero","inputs","run","demo","results","note","footer","error"] {
        assert_eq!(PAGE.matches(&format!("\"{}\":", k)).count(), 3, "key {}", k);
    }
    for s in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1443-lang"] {
        assert!(PAGE.contains(s), "{}", s);
    }
}
#[test] fn readmes_linked() {
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    for f in ["README.pt-BR.md", "README.es.md"] {
        assert!(std::fs::read_to_string(f).unwrap().contains("README.md"));
    }
}
