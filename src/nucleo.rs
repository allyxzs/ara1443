//! Two-component rotation-curve model: baryons + dark halo.
#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub v_observed_km_s: f64, pub v_baryon_km_s: f64, pub v_halo_km_s: f64,
    pub halo_fraction_pct: f64, pub enclosed_mass_1e10_msun: f64, pub dark_to_baryon_ratio: f64,
}
pub fn v_observed(v_flat: f64, r_kpc: f64) -> f64 { v_flat * (1.0 - (-r_kpc / 4.0).exp()) }
pub fn v_baryon(peak: f64, r_kpc: f64) -> f64 {
    let x = r_kpc / 5.0; peak * (2.0 * x / (1.0 + x * x)).sqrt()
}
pub fn analyze(v_flat: f64, radius_kpc: f64, baryon_peak: f64) -> Result<Resultado, String> {
    if !(10.0..=600.0).contains(&v_flat) { return Err("v_flat_km_s out of range 10..600".into()); }
    if !(0.1..=200.0).contains(&radius_kpc) { return Err("radius_kpc out of range 0.1..200".into()); }
    if !(0.0..=600.0).contains(&baryon_peak) { return Err("baryon_peak_km_s out of range 0..600".into()); }
    let vo = v_observed(v_flat, radius_kpc);
    let vb = v_baryon(baryon_peak, radius_kpc);
    let vh = (vo * vo - vb * vb).max(0.0).sqrt();
    // M = v^2 r / G ; factor converts (km/s)^2 * kpc to solar masses.
    let mass = vo * vo * radius_kpc * 2.325e5 / 1e10;
    Ok(Resultado {
        v_observed_km_s: r2(vo), v_baryon_km_s: r2(vb), v_halo_km_s: r2(vh),
        halo_fraction_pct: r2(if vo > 0.0 { vh * vh / (vo * vo) * 100.0 } else { 0.0 }),
        enclosed_mass_1e10_msun: r2(mass),
        dark_to_baryon_ratio: r2(if vb > 0.0 { vh * vh / (vb * vb) } else { 0.0 }),
    })
}
fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }
pub fn demo() -> Resultado { analyze(220.0, 30.0, 160.0).unwrap() }
impl Resultado {
    pub fn to_json(&self) -> String {
        format!("{{\"v_observed_km_s\":{},\"v_baryon_km_s\":{},\"v_halo_km_s\":{},\"halo_fraction_pct\":{},\"enclosed_mass_1e10_msun\":{},\"dark_to_baryon_ratio\":{}}}",
            self.v_observed_km_s, self.v_baryon_km_s, self.v_halo_km_s,
            self.halo_fraction_pct, self.enclosed_mass_1e10_msun, self.dark_to_baryon_ratio)
    }
}
pub fn num(body: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = body.find(&pat)? + pat.len();
    let rest = body[i..].trim_start_matches([':', ' ', '\t']);
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'))).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
