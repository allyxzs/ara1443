use ara1443::grafico::grafico_svg;
use ara1443::nucleo::{analyze, demo, num, Resultado};
fn show(r: &Resultado, lang: &str) {
    let (a, b, c) = match lang {
        "pt" => ("velocidade observada (km/s)", "só bárions (km/s)", "fração do halo (%)"),
        "es" => ("velocidad observada (km/s)", "solo bariones (km/s)", "fracción del halo (%)"),
        _ => ("observed speed (km/s)", "baryons alone (km/s)", "halo share (%)"),
    };
    println!("{}: {}", a, r.v_observed_km_s);
    println!("{}: {}", b, r.v_baryon_km_s);
    println!("{}: {}", c, r.halo_fraction_pct);
    println!("{}", r.to_json());
}
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    if let Some(i) = args.iter().position(|x| x == "--lang") {
        if i + 1 < args.len() { lang = args[i + 1].clone(); }
        args.drain(i..=(i + 1).min(args.len() - 1));
    }
    match args.first().map(|s| s.as_str()) {
        Some("--version") => println!("ara1443 1.0.0"),
        Some("demo") => show(&demo(), &lang),
        Some("analyze") => {
            let body = std::fs::read_to_string(&args[1]).expect("read example json");
            let r = analyze(num(&body, "v_flat_km_s").unwrap_or(220.0),
                num(&body, "radius_kpc").unwrap_or(30.0),
                num(&body, "baryon_peak_km_s").unwrap_or(160.0)).expect("valid input");
            show(&r, &lang);
        }
        Some("grafico") => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(path, grafico_svg()).expect("write grafico");
            println!("wrote {}", path);
        }
        Some("serve") => ara1443::web::serve(),
        _ => println!("usage: ara1443 demo|analyze <file.json>|grafico [path]|serve|--version [--lang en|pt|es]"),
    }
}
