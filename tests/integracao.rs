use ara1807::json::parse_input;
use ara1807::nucleo::{compute, demo_input};
use ara1807::web::{handle_request, PAGE_HTML};

#[test]
fn demo_trip_numbers() {
    let r = compute(&demo_input()).unwrap();
    assert!((r.litres - 33.6).abs() < 0.01, "{}", r.litres);
    assert!((r.total_cost - 235.30).abs() < 0.02, "{}", r.total_cost);
    assert!((r.per_person - 78.43).abs() < 0.02, "{}", r.per_person);
    assert_eq!(r.refuel_stops, 1);
    assert!((r.arrival_fuel_l - 29.4).abs() < 0.01, "{}", r.arrival_fuel_l);
    assert!((r.range_now_km - 225.0).abs() < 0.01);
}

#[test]
fn no_stop_when_fuel_is_enough() {
    let mut input = demo_input();
    input.distance_km = 200.0;
    let r = compute(&input).unwrap();
    assert_eq!(r.refuel_stops, 0);
}

#[test]
fn validation_and_json() {
    let mut input = demo_input();
    input.current_fuel_l = 99.0;
    assert!(compute(&input).is_err());
    let parsed = parse_input(
        "{\"distance_km\":420,\"consumption_km_l\":12.5,\"fuel_price\":5.89,\"tolls\":[12.4,9.8,15.2],\"passengers\":3,\"tank_l\":45,\"current_fuel_l\":18,\"avg_speed_kmh\":90}",
    )
    .unwrap();
    let r = compute(&parsed).unwrap();
    assert!((r.tolls_total - 37.4).abs() < 0.01);
    assert!(parse_input("{}").is_err());
}

#[test]
fn http_health_demo_and_post() {
    let (status, _, body) = handle_request("GET /api/health HTTP/1.1\r\n\r\n");
    assert!(status.starts_with("200"), "{status}");
    assert!(body.contains("\"agente\":\"ara1807\""), "{body}");
    assert!(body.contains("\"porta\":18070"), "{body}");
    let (status, _, body) = handle_request("GET /api/demo HTTP/1.1\r\n\r\n");
    assert!(status.starts_with("200"));
    assert!(body.contains("\"total_cost\":235.30"), "{body}");
    let req = format!(
        "POST /api/calc HTTP/1.1\r\n\r\n{}",
        "{\"distance_km\": 420, \"consumption_km_l\": 12.5, \"fuel_price\": 5.89, \"tolls\": [12.4, 9.8, 15.2], \"passengers\": 3, \"tank_l\": 45, \"current_fuel_l\": 18, \"avg_speed_kmh\": 90}"
    );
    let (status, _, _) = handle_request(&req);
    assert!(status.starts_with("200"), "{status}");
    let (status, _, _) = handle_request("POST /api/calc HTTP/1.1\r\n\r\n{}");
    assert!(status.starts_with("400"), "{status}");
}

fn dict_keys(lang: &str) -> std::collections::BTreeSet<String> {
    let pat = format!("\"{}\":{{", lang);
    let start = PAGE_HTML.find(&pat).expect("dictionary") + pat.len();
    let end = PAGE_HTML[start..].find('}').expect("dict end") + start;
    let body = &PAGE_HTML[start..end];
    let mut keys = std::collections::BTreeSet::new();
    let bytes: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut key = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                key.push(bytes[j]);
                j += 1;
            }
            if j + 1 < bytes.len() && bytes[j + 1] == ':' {
                keys.insert(key);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn trilingual_page_and_readmes() {
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage", "ara1807-lang"] {
        assert!(PAGE_HTML.contains(needle), "{needle}");
    }
    assert_eq!(dict_keys("en"), dict_keys("pt"));
    assert_eq!(dict_keys("en"), dict_keys("es"));
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{root}/{f}")).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f {
                assert!(text.contains(other), "{f} -> {other}");
            }
        }
    }
}
