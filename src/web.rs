use crate::nucleo::{analyze, demo, num};
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORT: u16 = 14430;
pub const PAGE: &str = include_str!("pagina.html");
pub fn respond(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1443\",\"porta\":{}}}", PORT)),
        ("GET", "/api/demo") => (200, "application/json", demo().to_json()),
        ("POST", "/api/analyze") => {
            let r = (|| {
                let vf = num(body, "v_flat_km_s").ok_or("missing v_flat_km_s")?;
                let rk = num(body, "radius_kpc").ok_or("missing radius_kpc")?;
                let bp = num(body, "baryon_peak_km_s").unwrap_or(160.0);
                analyze(vf, rk, bp)
            })();
            match r {
                Ok(v) => (200, "application/json", v.to_json()),
                Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
            }
        }
        _ => (404, "application/json", "{\"error\":\"not found\"}".into()),
    }
}
pub fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:14430");
    println!("ARA 1443 Dark Matter Lab at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 16384];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or("GET").to_string();
            let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
            let (code, ct, out) = respond(&method, &path, &body);
            let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                code, ct, out.len(), out);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
