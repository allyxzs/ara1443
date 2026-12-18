use crate::nucleo::{v_baryon, v_observed};
pub fn grafico_svg() -> String {
    let (mut obs, mut bar) = (String::new(), String::new());
    for i in 0..=60 {
        let r = i as f64 / 60.0 * 40.0;
        let x = 70.0 + r / 40.0 * 760.0;
        obs.push_str(&format!("{:.1},{:.1} ", x, 430.0 - v_observed(220.0, r) / 260.0 * 360.0));
        bar.push_str(&format!("{:.1},{:.1} ", x, 430.0 - v_baryon(160.0, r) / 260.0 * 360.0));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"900\" height=\"500\" viewBox=\"0 0 900 500\"><rect width=\"900\" height=\"500\" fill=\"#070b14\"/><text x=\"70\" y=\"45\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#eef2ff\">Rotation curve: observed vs baryons only</text><line x1=\"70\" y1=\"430\" x2=\"830\" y2=\"430\" stroke=\"#5a698c\" stroke-width=\"2\"/><polyline fill=\"none\" stroke=\"#a5b4fc\" stroke-width=\"4\" points=\"{}\"/><polyline fill=\"none\" stroke=\"#fbbf24\" stroke-width=\"3\" stroke-dasharray=\"8 6\" points=\"{}\"/><text x=\"70\" y=\"470\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#aab6d3\">radius 0 → 40 kpc · ARA 1443 · toy two-component model</text></svg>\n", obs.trim(), bar.trim())
}
