//! Local HTTP server (std TcpListener) + trilingual gauge page.
use std::io::{Read, Write};
use std::net::TcpListener;

use crate::json::{error_json, parse_input, result_json};
use crate::nucleo::{compute, demo_input};

pub const PORT: u16 = 18070;

// Trilingual page (EN default, PT, ES); preference saved in localStorage.
pub const PAGE_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1807 · Car Trip Fuel Calculator</title>
<style>
:root{--accent:#facc15;--accent2:#fb923c;--bg:#161104;--panel:#2a2108;
--text:#f4f6fb;--muted:#a7b0c2;--line:#ffffff1f;--glass:#ffffff0d}
*{box-sizing:border-box}
body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:var(--text);
background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--accent) 26%,transparent),transparent),
radial-gradient(700px 420px at -10% 110%,color-mix(in srgb,var(--accent2) 20%,transparent),transparent),var(--bg);
min-height:100vh;padding:22px 16px 40px}
.wrap{max-width:1020px;margin:0 auto}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;min-width:0}
.logo{width:58px;height:58px;flex:none;border-radius:16px;background:var(--glass);border:1px solid var(--line);
display:grid;place-items:center}
.logo svg{width:42px;height:42px;fill:var(--accent);stroke:var(--accent)}
h1{margin:0;font-size:clamp(22px,4vw,34px);letter-spacing:-.02em}
.sub{color:var(--muted);margin:5px 0 0;max-width:620px;line-height:1.45}
.tag{display:inline-block;margin-top:9px;padding:4px 11px;border-radius:99px;border:1px solid var(--accent);
color:var(--accent);font-size:12px;font-weight:700}
.langs{display:flex;gap:6px;background:var(--glass);border:1px solid var(--line);border-radius:99px;padding:5px}
.langs button{border:0;background:transparent;color:var(--muted);font-weight:800;padding:7px 14px;
border-radius:99px;cursor:pointer;font-size:13px}
.langs button.on{background:var(--accent);color:#0b0f16}
.panel{background:color-mix(in srgb,var(--panel) 82%,transparent);border:1px solid var(--line);
border-radius:24px;padding:20px;margin-top:18px;backdrop-filter:blur(10px)}
.panel h2{margin:0 0 14px;font-size:16px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:12px}
.field{display:flex;flex-direction:column;gap:6px;font-size:13px;color:var(--muted)}
.field input{background:#0007;border:1px solid var(--line);border-radius:12px;color:var(--text);
padding:11px 12px;font-size:16px;width:100%}
.field input:focus{outline:2px solid var(--accent)}
.check{display:flex;gap:9px;align-items:center;font-size:14px;color:var(--muted);padding-top:24px}
.check input{width:19px;height:19px;accent-color:var(--accent)}
.actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:16px}
.btn{border:0;border-radius:99px;padding:12px 22px;font-weight:800;font-size:15px;cursor:pointer}
.btn.primary{background:linear-gradient(90deg,var(--accent),var(--accent2));color:#0b0f16}
.btn.ghost{background:transparent;border:1px solid var(--line);color:var(--text)}
.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(145px,1fr));gap:12px;margin-bottom:14px}
.card{background:var(--glass);border:1px solid var(--line);border-radius:18px;padding:15px}
.card .v{font-size:27px;font-weight:900;color:var(--accent);overflow-wrap:anywhere}
.card .k{color:var(--muted);font-size:12.5px;margin-top:3px}
.sub2{color:var(--muted);font-size:12.5px}
.pill{display:inline-block;padding:7px 13px;border-radius:99px;border:1px solid var(--line);
background:var(--glass);font-size:13px}
.pill.hot{border-color:var(--accent);color:var(--accent)}
.pill.warn{border-color:#f59e0b;color:#fbbf24}
.gear{display:flex;flex-wrap:wrap;gap:8px}
.sec{margin:18px 0 10px;font-size:15px}
.err{color:#fca5a5}
footer{color:var(--muted);font-size:12.5px;margin-top:20px;text-align:center}
.limits{color:var(--muted);line-height:1.55;font-size:14px}
.gauge-wrap{padding-top:8px}
.gauge{width:min(340px,80%);display:block;margin:0 auto}
#needle{transition:transform 1s ease}
#gaugeArc{transition:stroke-dashoffset 1s ease}
.road{height:16px;border-radius:8px;background:#0009;border:1px solid var(--line);position:relative;overflow:hidden;margin-top:4px}
.road:after{content:"";position:absolute;left:0;right:0;top:6px;border-top:3px dashed var(--accent);opacity:.8}
.receipt{background:var(--glass);border:1px dashed var(--line);border-radius:16px;padding:16px 20px;font-size:14px}
.receipt div{display:flex;justify-content:space-between;padding:5px 0;border-bottom:1px dotted var(--line)}
.receipt .grand{font-size:22px;font-weight:900;color:var(--accent);border-bottom:0}
</style>
</head>
<body>
<div class="wrap">
<header>
  <div class="brand">
    <div class="logo"><svg viewBox="0 0 96 96" aria-hidden="true"><path d="M18 58 A30 30 0 0 1 78 58" fill="none" stroke-width="8" stroke-linecap="round"/><line x1="48" y1="58" x2="64" y2="38" stroke-width="7" stroke-linecap="round"/><circle cx="48" cy="58" r="7"/></svg></div>
    <div>
      <h1 data-i18n="title"></h1>
      <p class="sub" data-i18n="subtitle"></p>
      <span class="tag" data-i18n="heroTag"></span>
    </div>
  </div>
  <nav class="langs" aria-label="Language">
    <button type="button" data-lang="en">EN</button>
    <button type="button" data-lang="pt">PT</button>
    <button type="button" data-lang="es">ES</button>
  </nav>
</header>
<section class="panel"><div class="gauge-wrap"><svg viewBox="0 0 220 130" class="gauge">
<path d="M20 115 A90 90 0 0 1 200 115" fill="none" stroke="#ffffff22" stroke-width="14" stroke-linecap="round"/>
<path id="gaugeArc" d="M20 115 A90 90 0 0 1 200 115" fill="none" stroke="var(--accent)" stroke-width="14" stroke-linecap="round" stroke-dasharray="283" stroke-dashoffset="120"/>
<line id="needle" x1="110" y1="115" x2="110" y2="48" stroke="var(--accent2)" stroke-width="5" stroke-linecap="round" transform="rotate(-40 110 115)"/>
<circle cx="110" cy="115" r="10" fill="var(--accent)"/>
<text x="18" y="128" fill="#fca5a5" font-size="13" font-weight="800">E</text>
<text x="196" y="128" fill="#86efac" font-size="13" font-weight="800">F</text></svg>
<div class="road"></div></div></section>
<section class="panel">
  <h2 data-i18n="inputs"></h2>
  <div class="grid"><label class="field"><span data-i18n="f_distance_km"></span><input type="number" id="f_distance_km" value="420" step="10"></label><label class="field"><span data-i18n="f_consumption_km_l"></span><input type="number" id="f_consumption_km_l" value="12.5" step="0.5"></label><label class="field"><span data-i18n="f_fuel_price"></span><input type="number" id="f_fuel_price" value="5.89" step="0.01"></label><label class="field"><span data-i18n="f_passengers"></span><input type="number" id="f_passengers" value="3" step="1"></label><label class="field"><span data-i18n="f_tank_l"></span><input type="number" id="f_tank_l" value="45" step="1"></label><label class="field"><span data-i18n="f_current_fuel_l"></span><input type="number" id="f_current_fuel_l" value="18" step="1"></label><label class="field"><span data-i18n="f_avg_speed_kmh"></span><input type="number" id="f_avg_speed_kmh" value="90" step="5"></label><label class="field"><span data-i18n="f_tolls_total"></span><input type="number" id="f_tolls_total" value="37.4" step="0.1"></label></div>
  <div class="actions">
    <button class="btn primary" id="runBtn" type="button" data-i18n="run"></button>
    <button class="btn ghost" id="demoBtn" type="button" data-i18n="demo"></button>
  </div>
</section>
<section class="panel">
  <h2 data-i18n="results"></h2>
  <div id="results"><p class="sub2" data-i18n="loading"></p></div>
</section>
<section class="panel">
  <h2 data-i18n="limits"></h2>
  <p class="limits" data-i18n="limitsText"></p>
</section>
<footer data-i18n="footer"></footer>
</div>
<script>
var I18N = {"en":{"inputs":"Your numbers","run":"Calculate","demo":"Load demo","results":"Result","limits":"Honest limits","loading":"Loading demo…","error":"Could not calculate. Check the values and try again.","footer":"Local only · 127.0.0.1 · no account, no telemetry, zero dependencies.","f_distance_km":"Distance (km)","f_consumption_km_l":"Consumption (km/L)","f_fuel_price":"Fuel price / L","f_passengers":"Passengers splitting","f_tolls_total":"Tolls total","f_tank_l":"Tank (L)","f_current_fuel_l":"Fuel now (L)","f_avg_speed_kmh":"Average speed (km/h)","r_litres":"Fuel needed (L)","r_fuel_cost":"Fuel cost","r_tolls":"Tolls","r_total":"Trip total","r_per_person":"Per passenger","r_per_km":"Cost / km","r_range_now":"Range now (km)","r_range_full":"Full-tank range (km)","r_stops":"Refuel stops","r_arrival_fuel":"Fuel on arrival (L)","r_drive":"Driving (h)","r_total_time":"Total time (h)","title":"Car Trip Fuel Calculator","subtitle":"The gauge, the road and the receipt: fuel, tolls, refuel stops and the fair split per passenger.","heroTag":"Fuel gauge · local only","limitsText":"Honest limits: consumption, prices and tolls are the numbers you type — real burn varies with load, weather, terrain and driving style, and tolls change. Keep a fuel reserve and check official toll and fuel prices before a long trip."},"pt":{"inputs":"Seus números","run":"Calcular","demo":"Carregar demo","results":"Resultado","limits":"Limites honestos","loading":"Carregando demo…","error":"Não foi possível calcular. Confira os valores e tente de novo.","footer":"Só local · 127.0.0.1 · sem conta, sem telemetria, zero dependências.","f_distance_km":"Distância (km)","f_consumption_km_l":"Consumo (km/L)","f_fuel_price":"Preço do combustível / L","f_passengers":"Passageiros dividindo","f_tolls_total":"Total de pedágios","f_tank_l":"Tanque (L)","f_current_fuel_l":"Combustível agora (L)","f_avg_speed_kmh":"Velocidade média (km/h)","r_litres":"Combustível necessário (L)","r_fuel_cost":"Custo do combustível","r_tolls":"Pedágios","r_total":"Total da viagem","r_per_person":"Por passageiro","r_per_km":"Custo / km","r_range_now":"Autonomia agora (km)","r_range_full":"Autonomia tanque cheio (km)","r_stops":"Paradas para abastecer","r_arrival_fuel":"Combustível na chegada (L)","r_drive":"Dirigindo (h)","r_total_time":"Tempo total (h)","title":"Car Trip Fuel Calculator","subtitle":"O marcador, a estrada e o recibo: combustível, pedágios, paradas para abastecer e a divisão justa por passageiro.","heroTag":"Marcador de combustível · só local","limitsText":"Limites honestos: consumo, preços e pedágios são os números que você digita — o gasto real varia com carga, tempo, relevo e estilo de direção, e pedágios mudam. Mantenha reserva de combustível e confira preços oficiais de pedágio e combustível antes de uma viagem longa."},"es":{"inputs":"Tus números","run":"Calcular","demo":"Cargar demo","results":"Resultado","limits":"Límites honestos","loading":"Cargando demo…","error":"No se pudo calcular. Revisa los valores e inténtalo de nuevo.","footer":"Solo local · 127.0.0.1 · sin cuenta, sin telemetría, cero dependencias.","f_distance_km":"Distancia (km)","f_consumption_km_l":"Consumo (km/L)","f_fuel_price":"Precio del combustible / L","f_passengers":"Pasajeros repartiendo","f_tolls_total":"Total de peajes","f_tank_l":"Depósito (L)","f_current_fuel_l":"Combustible ahora (L)","f_avg_speed_kmh":"Velocidad media (km/h)","r_litres":"Combustible necesario (L)","r_fuel_cost":"Coste del combustible","r_tolls":"Peajes","r_total":"Total del viaje","r_per_person":"Por pasajero","r_per_km":"Coste / km","r_range_now":"Autonomía ahora (km)","r_range_full":"Autonomía depósito lleno (km)","r_stops":"Paradas para repostar","r_arrival_fuel":"Combustible al llegar (L)","r_drive":"Conduciendo (h)","r_total_time":"Tiempo total (h)","title":"Car Trip Fuel Calculator","subtitle":"El indicador, la carretera y el recibo: combustible, peajes, paradas para repostar y el reparto justo por pasajero.","heroTag":"Indicador de combustible · solo local","limitsText":"Límites honestos: consumo, precios y peajes son los números que escribes — el gasto real varía con carga, tiempo, terreno y estilo de conducción, y los peajes cambian. Mantén reserva de combustible y revisa precios oficiales de peajes y combustible antes de un viaje largo."}};
var FIELDS = ["distance_km", "consumption_km_l", "fuel_price", "passengers", "tank_l", "current_fuel_l", "avg_speed_kmh", "tolls_total"];
var TYPES = {"distance_km": "number", "consumption_km_l": "number", "fuel_price": "number", "passengers": "number", "tank_l": "number", "current_fuel_l": "number", "avg_speed_kmh": "number", "tolls_total": "number"};
var ENDPOINT = "/api/calc";
var lang = localStorage.getItem("ara1807-lang") || "en";
if (!I18N[lang]) lang = "en";
var lastData = null;
function el(id){ return document.getElementById(id); }
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function fmt(n,d){ return Number(n).toLocaleString(lang==="en"?"en-US":(lang==="pt"?"pt-BR":"es-ES"),
  {minimumFractionDigits:d, maximumFractionDigits:d}); }
function esc(s){ return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;"); }
function card(k,v,sub){ return '<div class="card"><div class="v">'+v+'</div><div class="k">'+k+'</div>'
  + (sub ? '<div class="sub2">'+sub+'</div>' : '') + '</div>'; }
function applyLang(next){
  lang = I18N[next] ? next : "en";
  localStorage.setItem("ara1807-lang", lang);
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(function(n){
    n.textContent = t(n.getAttribute("data-i18n"));
  });
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on", b.getAttribute("data-lang") === lang);
  });
  if (lastData) render(lastData);
}
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click", function(){ applyLang(b.getAttribute("data-lang")); });
});
function collect(){
  var body = {};
  FIELDS.forEach(function(f){
    var input = el("f_" + f);
    if (TYPES[f] === "checkbox") body[f] = input.checked;
    else if (TYPES[f] === "time") body[f] = input.value;
    else body[f] = parseFloat(input.value);
  });
  return body;
}
function show(data){ lastData = data; render(data); }
function fail(){ el("results").innerHTML = '<p class="err">' + t("error") + '</p>'; }
el("runBtn").addEventListener("click", function(){
  fetch(ENDPOINT, {method:"POST", headers:{"Content-Type":"application/json"},
    body: JSON.stringify(collect())})
    .then(function(r){ if(!r.ok) throw new Error(r.status); return r.json(); })
    .then(show).catch(fail);
});
el("demoBtn").addEventListener("click", loadDemo);
function loadDemo(){
  fetch("/api/demo").then(function(r){ return r.json(); }).then(show).catch(fail);
}

function render(d){
  var frac=Math.max(0,Math.min(1,d.arrival_fuel_l/Math.max(1,d.tank_l)));
  el('needle').setAttribute('transform','rotate('+(-90+frac*180)+' 110 115)');
  el('gaugeArc').setAttribute('stroke-dashoffset',String(283*(1-frac)));
  var h='<div class="cards">'
    +card(t('r_total'),'$'+fmt(d.total_cost,2),'')+card(t('r_per_person'),'$'+fmt(d.per_person,2),'')
    +card(t('r_litres'),fmt(d.litres,1),'')+card(t('r_stops'),fmt(d.refuel_stops,0),'')
    +card(t('r_range_now'),fmt(d.range_now_km,0),'')+card(t('r_total_time'),fmt(d.total_time_h,1),'')+'</div>';
  h+='<div class="receipt">'
    +line(t('r_fuel_cost'),'$'+fmt(d.fuel_cost,2))+line(t('r_tolls'),'$'+fmt(d.tolls_total,2))
    +line(t('r_per_km'),'$'+fmt(d.cost_per_km,2))+line(t('r_range_full'),fmt(d.range_full_km,0)+' km')
    +line(t('r_arrival_fuel'),fmt(d.arrival_fuel_l,1)+' L')+line(t('r_drive'),fmt(d.drive_time_h,1)+' h')
    +'<div class="grand"><span>'+t('r_total')+'</span><span>$'+fmt(d.total_cost,2)+'</span></div></div>';
  el('results').innerHTML=h;
}
function line(k,v){return '<div><span>'+k+'</span><b>'+v+'</b></div>';}

applyLang(lang);
loadDemo();
</script>
</body>
</html>
"##;

fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, ctype, body.len(), body
    );
    let _ = stream.write_all(resp.as_bytes());
}

pub fn handle_request(req: &str) -> (String, String, String) {
    let mut parts = req.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.lines().next().unwrap_or("").split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("/");
    match (method, path) {
        ("GET", "/") => ("200 OK".into(), "text/html; charset=utf-8".into(), PAGE_HTML.into()),
        ("GET", "/api/health") => (
            "200 OK".into(), "application/json".into(),
            format!("{{\"ok\":true,\"agente\":\"ara1807\",\"porta\":{}}}", PORT),
        ),
        ("GET", "/api/demo") => {
            let r = compute(&demo_input()).expect("demo input is valid");
            ("200 OK".into(), "application/json".into(), result_json(&r))
        }
        ("POST", "/api/calc") => match parse_input(body).and_then(|i| compute(&i)) {
            Ok(r) => ("200 OK".into(), "application/json".into(), result_json(&r)),
            Err(e) => ("400 Bad Request".into(), "application/json".into(), error_json(&e)),
        },
        _ => ("404 Not Found".into(), "application/json".into(), error_json("not found")),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ara1807 Car Trip Fuel Calculator at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 16384];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).into_owned();
        let (status, ctype, body) = handle_request(&req);
        respond(&mut stream, &status, &ctype, &body);
    }
    Ok(())
}
