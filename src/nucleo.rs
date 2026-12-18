//! Car Trip Fuel Calculator core: fuel, tolls, refuel stops, fair split.

#[derive(Debug, Clone)]
pub struct Input {
    pub distance_km: f64,
    pub consumption_km_l: f64,
    pub fuel_price: f64,
    pub tolls: Vec<f64>,
    pub tolls_total: Option<f64>,
    pub passengers: f64,
    pub tank_l: f64,
    pub current_fuel_l: f64,
    pub avg_speed_kmh: f64,
}

#[derive(Debug, Clone)]
pub struct Result {
    pub litres: f64,
    pub fuel_cost: f64,
    pub tolls_total: f64,
    pub total_cost: f64,
    pub per_person: f64,
    pub cost_per_km: f64,
    pub range_now_km: f64,
    pub range_full_km: f64,
    pub refuel_stops: u32,
    pub arrival_fuel_l: f64,
    pub tank_l: f64,
    pub drive_time_h: f64,
    pub total_time_h: f64,
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn compute(input: &Input) -> std::result::Result<Result, String> {
    if input.distance_km <= 0.0 || input.consumption_km_l <= 0.0 || input.tank_l <= 0.0
        || input.avg_speed_kmh <= 0.0
    {
        return Err("distance, consumption, tank and speed must be positive".into());
    }
    if input.fuel_price < 0.0 || input.current_fuel_l < 0.0 || input.passengers < 1.0 {
        return Err("fuel price and current fuel cannot be negative; passengers >= 1".into());
    }
    if input.current_fuel_l > input.tank_l {
        return Err("current fuel cannot exceed the tank".into());
    }
    let litres = input.distance_km / input.consumption_km_l;
    let fuel_cost = litres * input.fuel_price;
    let tolls_total = if input.tolls.is_empty() {
        input.tolls_total.unwrap_or(0.0)
    } else {
        input.tolls.iter().sum()
    };
    if tolls_total < 0.0 {
        return Err("tolls cannot be negative".into());
    }
    let total = fuel_cost + tolls_total;
    let stops = if litres <= input.current_fuel_l {
        0
    } else {
        ((litres - input.current_fuel_l) / input.tank_l).ceil() as u32
    };
    let arrival = input.current_fuel_l + stops as f64 * input.tank_l - litres;
    let drive_h = input.distance_km / input.avg_speed_kmh;
    Ok(Result {
        litres: r2(litres),
        fuel_cost: r2(fuel_cost),
        tolls_total: r2(tolls_total),
        total_cost: r2(total),
        per_person: r2(total / input.passengers),
        cost_per_km: r2(total / input.distance_km),
        range_now_km: r2(input.current_fuel_l * input.consumption_km_l),
        range_full_km: r2(input.tank_l * input.consumption_km_l),
        refuel_stops: stops,
        arrival_fuel_l: r2(arrival),
        tank_l: input.tank_l,
        drive_time_h: r2(drive_h),
        total_time_h: r2(drive_h + stops as f64 * 0.25),
    })
}

pub fn demo_input() -> Input {
    Input {
        distance_km: 420.0,
        consumption_km_l: 12.5,
        fuel_price: 5.89,
        tolls: vec![12.4, 9.8, 15.2],
        tolls_total: None,
        passengers: 3.0,
        tank_l: 45.0,
        current_fuel_l: 18.0,
        avg_speed_kmh: 90.0,
    }
}

pub fn demo_text(lang: &str) -> String {
    let header = match lang {
        "pt" => "ARA 1807 Car Trip Fuel Calculator — demo (420 km, 12,5 km/L)",
        "es" => "ARA 1807 Car Trip Fuel Calculator — demo (420 km, 12,5 km/L)",
        _ => "ARA 1807 Car Trip Fuel Calculator — demo (420 km, 12.5 km/L)",
    };
    let r = compute(&demo_input()).expect("demo input is valid");
    format!(
        "{header}\nfuel {:.1} L = ${:.2}, tolls ${:.2}, total ${:.2} (${:.2} per passenger)\nrange now {:.0} km, {} refuel stop(s), arrival fuel {:.1} L, total time {:.1} h\n",
        r.litres, r.fuel_cost, r.tolls_total, r.total_cost, r.per_person,
        r.range_now_km, r.refuel_stops, r.arrival_fuel_l, r.total_time_h
    )
}

pub struct Bar {
    pub label: &'static str,
    pub value: f64,
    pub display: String,
}

pub fn chart_bars() -> Vec<Bar> {
    let r = compute(&demo_input()).expect("demo input is valid");
    vec![
        Bar { label: "fuel", value: r.fuel_cost, display: format!("${:.0}", r.fuel_cost) },
        Bar { label: "tolls", value: r.tolls_total, display: format!("${:.0}", r.tolls_total) },
        Bar { label: "total", value: r.total_cost, display: format!("${:.0}", r.total_cost) },
        Bar { label: "per person", value: r.per_person, display: format!("${:.0}", r.per_person) },
    ]
}
