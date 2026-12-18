//! Minimal JSON helpers (no external crates): read numeric fields and a
//! numeric array from a flat object, serialize the result.

use crate::nucleo::{Input, Result};

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

fn field_array(obj: &str, key: &str) -> Vec<f64> {
    let pat = format!("\"{}\"", key);
    let Some(i) = obj.find(&pat) else { return Vec::new() };
    let rest = &obj[i + pat.len()..];
    let Some(open) = rest.find('[') else { return Vec::new() };
    let Some(close) = rest[open..].find(']') else { return Vec::new() };
    rest[open + 1..open + close]
        .split(',')
        .filter_map(|s| s.trim().parse::<f64>().ok())
        .collect()
}

pub fn parse_input(text: &str) -> std::result::Result<Input, String> {
    let need = |key: &str| field_num(text, key).ok_or_else(|| format!("missing {key}"));
    Ok(Input {
        distance_km: need("distance_km")?,
        consumption_km_l: need("consumption_km_l")?,
        fuel_price: need("fuel_price")?,
        tolls: field_array(text, "tolls"),
        tolls_total: field_num(text, "tolls_total"),
        passengers: field_num(text, "passengers").unwrap_or(1.0),
        tank_l: need("tank_l")?,
        current_fuel_l: field_num(text, "current_fuel_l").unwrap_or(0.0),
        avg_speed_kmh: field_num(text, "avg_speed_kmh").unwrap_or(90.0),
    })
}

pub fn result_json(r: &Result) -> String {
    format!(
        "{{\"litres\":{:.2},\"fuel_cost\":{:.2},\"tolls_total\":{:.2},\"total_cost\":{:.2},\"per_person\":{:.2},\"cost_per_km\":{:.2},\"range_now_km\":{:.2},\"range_full_km\":{:.2},\"refuel_stops\":{},\"arrival_fuel_l\":{:.2},\"tank_l\":{:.2},\"drive_time_h\":{:.2},\"total_time_h\":{:.2}}}",
        r.litres, r.fuel_cost, r.tolls_total, r.total_cost, r.per_person,
        r.cost_per_km, r.range_now_km, r.range_full_km, r.refuel_stops,
        r.arrival_fuel_l, r.tank_l, r.drive_time_h, r.total_time_h
    )
}

pub fn error_json(msg: &str) -> String {
    let esc = msg.replace('\\', "\\\\").replace('"', "\\\"");
    format!("{{\"error\":\"{}\"}}", esc)
}
