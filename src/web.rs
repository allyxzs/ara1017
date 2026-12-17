//! Page: dark urban thermal map — clickable district tiles in magenta/orange
//! glass, microclimate card, query controls and aggregate stats.
//! Fully trilingual (EN default / PT / ES) via the I18N dictionary below.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1017 — Urban Climate Atlas</title>
<style>
*{box-sizing:border-box}
body{margin:0;min-height:100vh;color:#fdf3fa;
font-family:"Segoe UI",system-ui,-apple-system,Roboto,Helvetica,Arial,sans-serif;
background:
 radial-gradient(900px 480px at 12% -10%,rgba(255,46,126,.34),transparent 60%),
 radial-gradient(820px 460px at 92% 0%,rgba(255,106,26,.30),transparent 60%),
 radial-gradient(700px 520px at 50% 115%,rgba(94,35,180,.34),transparent 62%),
 linear-gradient(160deg,#12071c,#1d0a26 55%,#140a1e)}
.wrap{max-width:1180px;margin:0 auto;padding:22px 16px 40px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;flex-wrap:wrap;gap:14px;align-items:center;min-width:0}
.logo{display:grid;grid-template-columns:repeat(2,17px);gap:3px;padding:7px;border-radius:14px;
background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);
box-shadow:0 10px 30px rgba(0,0,0,.45)}
.logo i{width:17px;height:17px;border-radius:5px;display:block}
.logo i:nth-child(1){background:linear-gradient(135deg,#ff2e7e,#ff5a1f)}
.logo i:nth-child(2){background:linear-gradient(135deg,#c218c9,#ff2e7e)}
.logo i:nth-child(3){background:linear-gradient(135deg,#5b3df0,#c218c9)}
.logo i:nth-child(4){background:linear-gradient(135deg,#ff8a1f,#ffc21f)}
h1{margin:0;font-size:clamp(24px,4.4vw,38px);letter-spacing:.4px}
h1 .grad{background:linear-gradient(90deg,#ff2e7e,#ff8a1f);-webkit-background-clip:text;
background-clip:text;color:transparent}
.sub{margin:3px 0 0;color:#e5c3dd;font-size:14px}
.langs{display:flex;gap:6px;padding:5px;border-radius:999px;flex-wrap:wrap;
background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16)}
.langs button{border:0;cursor:pointer;font:inherit;font-weight:700;font-size:13px;
padding:7px 15px;border-radius:999px;background:transparent;color:#e5c3dd}
.langs button.on{background:linear-gradient(90deg,#ff2e7e,#ff8a1f);color:#fff;
box-shadow:0 4px 16px rgba(255,46,126,.45)}
.badge{display:inline-block;margin-top:14px;padding:6px 14px;border-radius:999px;font-size:13px;
color:#ffd9a8;background:rgba(255,138,31,.13);border:1px solid rgba(255,138,31,.45)}
main{display:grid;grid-template-columns:minmax(0,1.55fr) minmax(270px,.85fr);
gap:16px;margin-top:16px}
@media(max-width:860px){main{grid-template-columns:minmax(0,1fr)}}
.card{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.13);
border-radius:22px;padding:18px;backdrop-filter:blur(14px);
box-shadow:0 18px 44px rgba(0,0,0,.42)}
.card h2{margin:0 0 4px;font-size:18px}
.hint{margin:0 0 14px;color:#d9b8d4;font-size:13px}
.map{display:grid;grid-template-columns:repeat(auto-fit,minmax(148px,1fr));gap:11px}
.tile{border:1px solid rgba(255,255,255,.22);cursor:pointer;text-align:left;color:#fff;
font:inherit;border-radius:17px;padding:14px 13px;min-height:112px;position:relative;
display:flex;flex-direction:column;justify-content:space-between;gap:8px;
transition:transform .15s ease,box-shadow .15s ease}
.tile:hover{transform:translateY(-3px)}
.tile.sel{outline:3px solid #fff;box-shadow:0 12px 32px rgba(255,46,126,.55)}
.tile .nome{font-weight:700;font-size:15px;line-height:1.2;text-shadow:0 1px 6px rgba(0,0,0,.5)}
.tile .temp{font-size:30px;font-weight:800;line-height:1;text-shadow:0 2px 10px rgba(0,0,0,.45)}
.tile .verde{font-size:12px;color:#eaffef;text-shadow:0 1px 5px rgba(0,0,0,.55)}
.legend{display:flex;align-items:center;gap:10px;margin-top:15px;font-size:12px;color:#e5c3dd;flex-wrap:wrap}
.legend .bar{flex:1 1 140px;height:11px;border-radius:999px;
background:linear-gradient(90deg,#2e6ff2,#5b3df0,#c218c9,#ff2e7e,#ff8a1f)}
.side{display:flex;flex-direction:column;gap:16px;min-width:0}
.ficha-nome{font-size:26px;font-weight:800;margin:0 0 2px}
.ficha-temp{font-size:52px;font-weight:800;line-height:1.05;
background:linear-gradient(90deg,#ff2e7e,#ff8a1f);-webkit-background-clip:text;
background-clip:text;color:transparent}
.rows{display:grid;grid-template-columns:repeat(auto-fit,minmax(118px,1fr));gap:10px;margin-top:12px}
.row{background:rgba(0,0,0,.24);border:1px solid rgba(255,255,255,.1);border-radius:14px;padding:10px 12px}
.row small{display:block;color:#d9b8d4;font-size:11px;text-transform:uppercase;letter-spacing:.6px}
.row b{font-size:19px}
.pill{display:inline-block;padding:2px 10px;border-radius:999px;font-size:12px;font-weight:700}
.pill.low{background:rgba(64,224,140,.2);color:#8ff5b8}
.pill.moderate{background:rgba(255,194,31,.2);color:#ffd76a}
.pill.high{background:rgba(255,70,70,.24);color:#ff9d9d}
label.ctl{display:block;margin:13px 0 5px;font-size:13px;color:#e5c3dd}
label.ctl b{color:#fff;float:right}
input[type=range]{width:100%;accent-color:#ff2e7e}
select{width:100%;font:inherit;padding:10px 12px;border-radius:12px;color:#fdf3fa;
background:rgba(0,0,0,.32);border:1px solid rgba(255,255,255,.2)}
.btns{display:flex;flex-wrap:wrap;gap:9px;margin-top:16px}
.btn{border:0;cursor:pointer;font:inherit;font-weight:700;padding:11px 20px;border-radius:999px}
.btn.primary{background:linear-gradient(90deg,#ff2e7e,#ff8a1f);color:#fff;
box-shadow:0 8px 24px rgba(255,46,126,.45)}
.btn.ghost{background:rgba(255,255,255,.09);color:#fdf3fa;border:1px solid rgba(255,255,255,.2)}
.result{margin-top:12px;font-size:14px;color:#ffd9a8;min-height:20px}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:13px;margin-top:16px}
.stat{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.13);
border-radius:19px;padding:15px 17px;backdrop-filter:blur(14px)}
.stat small{display:block;color:#d9b8d4;font-size:11px;text-transform:uppercase;letter-spacing:.7px}
.stat b{font-size:30px;line-height:1.25}
.stat .nome{font-size:19px}
footer{margin-top:20px;color:#b98fb2;font-size:13px;text-align:center}
</style></head><body>
<div class="wrap">
<header>
  <div class="brand">
    <div class="logo" aria-hidden="true"><i></i><i></i><i></i><i></i></div>
    <div>
      <h1>ARA 1017 · <span class="grad" data-i18n="title">Urban Climate Atlas</span></h1>
      <p class="sub" data-i18n="subtitle">Heat, green cover and flood risk by district — 127.0.0.1:10170</p>
    </div>
  </div>
  <nav class="langs" aria-label="Language / Idioma">
    <button type="button" data-lang="en">EN</button>
    <button type="button" data-lang="pt">PT</button>
    <button type="button" data-lang="es">ES</button>
  </nav>
</header>
<span class="badge" data-i18n="fictionalBadge">Fictional demonstration city — invented data, not an official source</span>

<main>
  <section class="card">
    <h2 data-i18n="mapTitle">Thermal map of districts</h2>
    <p class="hint" data-i18n="mapHint">Click a district tile to open its microclimate card.</p>
    <div class="map" id="map"></div>
    <div class="legend"><span data-i18n="legendCool">cooler</span><div class="bar"></div><span data-i18n="legendHot">hotter</span></div>
  </section>

  <div class="side">
    <section class="card" aria-live="polite">
      <h2 data-i18n="detailTitle">Microclimate card</h2>
      <p class="ficha-nome" id="d-name">—</p>
      <div class="ficha-temp" id="d-temp">—</div>
      <div class="rows">
        <div class="row"><small data-i18n="heatIsland">Heat island</small><b id="d-heat">—</b></div>
        <div class="row"><small data-i18n="greenCover">Green cover</small><b id="d-green">—</b></div>
        <div class="row"><small data-i18n="floodRisk">Flood risk</small><b id="d-flood">—</b></div>
        <div class="row"><small data-i18n="population">Population</small><b id="d-pop">—</b></div>
        <div class="row"><small data-i18n="albedo">Albedo</small><b id="d-albedo">—</b></div>
      </div>
    </section>

    <section class="card">
      <h2 data-i18n="controlsTitle">Query the atlas</h2>
      <label class="ctl"><span data-i18n="minHeat">Minimum heat island (°C)</span><b id="v-heat">0.0</b></label>
      <input type="range" id="in-heat" min="0" max="7" step="0.5" value="0">
      <label class="ctl"><span data-i18n="maxGreen">Maximum green cover (%)</span><b id="v-green">100</b></label>
      <input type="range" id="in-green" min="0" max="100" step="5" value="100">
      <label class="ctl" for="in-sort" data-i18n="sortBy">Sort by</label>
      <select id="in-sort">
        <option value="heat" data-i18n="sortHeat">Heat island</option>
        <option value="green" data-i18n="sortGreen">Green cover</option>
        <option value="flood" data-i18n="sortFlood">Flood risk</option>
        <option value="population" data-i18n="sortPopulation">Population</option>
        <option value="albedo" data-i18n="sortAlbedo">Albedo</option>
        <option value="name" data-i18n="sortName">Name</option>
      </select>
      <div class="btns">
        <button type="button" class="btn primary" id="btn-apply" data-i18n="apply">Apply query</button>
        <button type="button" class="btn ghost" id="btn-reset" data-i18n="reset">Reset</button>
      </div>
      <p class="result" id="result" aria-live="polite"></p>
    </section>
  </div>
</main>

<section class="stats" aria-label="stats">
  <div class="stat"><small data-i18n="statDistricts">Districts shown</small><b id="s-count">—</b></div>
  <div class="stat"><small data-i18n="statAvgHeat">Average heat island</small><b id="s-heat">—</b></div>
  <div class="stat"><small data-i18n="statAvgGreen">Average green cover</small><b id="s-green">—</b></div>
  <div class="stat"><small data-i18n="statPopulation">Total population</small><b id="s-pop">—</b></div>
  <div class="stat"><small data-i18n="statHottest">Hottest district</small><b class="nome" id="s-hot">—</b></div>
</section>

<footer data-i18n="footer">Local and private: everything runs on your machine, nothing leaves it.</footer>
</div>

<script>
const I18N = {
en: {"title":"Urban Climate Atlas","subtitle":"Heat, green cover and flood risk by district — 127.0.0.1:10170","fictionalBadge":"Fictional demonstration city — invented data, not an official source","mapTitle":"Thermal map of districts","mapHint":"Click a district tile to open its microclimate card.","legendCool":"cooler","legendHot":"hotter","detailTitle":"Microclimate card","heatIsland":"Heat island","greenCover":"Green cover","floodRisk":"Flood risk","population":"Population","albedo":"Albedo","flood_low":"low","flood_moderate":"moderate","flood_high":"high","controlsTitle":"Query the atlas","minHeat":"Minimum heat island (°C)","maxGreen":"Maximum green cover (%)","sortBy":"Sort by","sortHeat":"Heat island","sortGreen":"Green cover","sortFlood":"Flood risk","sortPopulation":"Population","sortAlbedo":"Albedo","sortName":"Name","apply":"Apply query","reset":"Reset","statDistricts":"Districts shown","statAvgHeat":"Average heat island","statAvgGreen":"Average green cover","statPopulation":"Total population","statHottest":"Hottest district","resultCount":"{n} district(s) match the query.","noResults":"No district matches this query — loosen the filters.","errorPrefix":"Something went wrong: ","footer":"Local and private: everything runs on your machine, nothing leaves it."},
pt: {"title":"Atlas de Clima Urbano","subtitle":"Calor, cobertura verde e risco de enchente por distrito — 127.0.0.1:10170","fictionalBadge":"Cidade fictícia de demonstração — dados inventados, não é fonte oficial","mapTitle":"Mapa térmico dos distritos","mapHint":"Clique num distrito para abrir a ficha de microclima dele.","legendCool":"mais fresco","legendHot":"mais quente","detailTitle":"Ficha de microclima","heatIsland":"Ilha de calor","greenCover":"Cobertura verde","floodRisk":"Risco de enchente","population":"População","albedo":"Albedo","flood_low":"baixo","flood_moderate":"moderado","flood_high":"alto","controlsTitle":"Consultar o atlas","minHeat":"Ilha de calor mínima (°C)","maxGreen":"Cobertura verde máxima (%)","sortBy":"Ordenar por","sortHeat":"Ilha de calor","sortGreen":"Cobertura verde","sortFlood":"Risco de enchente","sortPopulation":"População","sortAlbedo":"Albedo","sortName":"Nome","apply":"Aplicar consulta","reset":"Limpar","statDistricts":"Distritos exibidos","statAvgHeat":"Ilha de calor média","statAvgGreen":"Cobertura verde média","statPopulation":"População total","statHottest":"Distrito mais quente","resultCount":"{n} distrito(s) correspondem à consulta.","noResults":"Nenhum distrito corresponde — afrouxe os filtros.","errorPrefix":"Algo deu errado: ","footer":"Local e privado: tudo roda na sua máquina, nada sai dela."},
es: {"title":"Atlas de Clima Urbano","subtitle":"Calor, cobertura verde y riesgo de inundación por distrito — 127.0.0.1:10170","fictionalBadge":"Ciudad ficticia de demostración — datos inventados, no es fuente oficial","mapTitle":"Mapa térmico de los distritos","mapHint":"Haz clic en un distrito para abrir su ficha de microclima.","legendCool":"más fresco","legendHot":"más caliente","detailTitle":"Ficha de microclima","heatIsland":"Isla de calor","greenCover":"Cobertura verde","floodRisk":"Riesgo de inundación","population":"Población","albedo":"Albedo","flood_low":"bajo","flood_moderate":"moderado","flood_high":"alto","controlsTitle":"Consultar el atlas","minHeat":"Isla de calor mínima (°C)","maxGreen":"Cobertura verde máxima (%)","sortBy":"Ordenar por","sortHeat":"Isla de calor","sortGreen":"Cobertura verde","sortFlood":"Riesgo de inundación","sortPopulation":"Población","sortAlbedo":"Albedo","sortName":"Nombre","apply":"Aplicar consulta","reset":"Restablecer","statDistricts":"Distritos mostrados","statAvgHeat":"Isla de calor media","statAvgGreen":"Cobertura verde media","statPopulation":"Población total","statHottest":"Distrito más caliente","resultCount":"{n} distrito(s) coinciden con la consulta.","noResults":"Ningún distrito coincide — relaja los filtros.","errorPrefix":"Algo salió mal: ","footer":"Local y privado: todo funciona en tu máquina, nada sale de ella."}
};
const LANG_TAGS = {en:"en", pt:"pt-BR", es:"es"};
let lang = localStorage.getItem("ara1017-lang") || "en";
if (!I18N[lang]) lang = "en";
let data = null, selected = null;
const t = k => (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k;
const esc = s => String(s).replace(/[&<>"]/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
const num = (n, dec) => n.toLocaleString(LANG_TAGS[lang], {minimumFractionDigits:dec, maximumFractionDigits:dec});

function heatColor(h){
  if (h >= 7) return "linear-gradient(140deg,#ff2e7e,#ff5a1f)";
  if (h >= 6) return "linear-gradient(140deg,#e91e9c,#ff2e7e)";
  if (h >= 5) return "linear-gradient(140deg,#c218c9,#e91e9c)";
  if (h >= 4) return "linear-gradient(140deg,#8e2de2,#c218c9)";
  if (h >= 3) return "linear-gradient(140deg,#5b3df0,#8e2de2)";
  if (h >= 2) return "linear-gradient(140deg,#2e6ff2,#5b3df0)";
  return "linear-gradient(140deg,#1597a5,#2e6ff2)";
}

function render(){
  if (!data) return;
  const map = document.getElementById("map");
  map.innerHTML = data.districts.map(d =>
    '<button type="button" class="tile' + (selected && selected.name === d.name ? " sel" : "") +
    '" data-name="' + esc(d.name) + '" aria-pressed="' + (selected && selected.name === d.name) +
    '" style="background:' + heatColor(d.heat_island_c) + '">' +
    '<span class="nome">' + esc(d.name) + '</span>' +
    '<span class="temp">+' + num(d.heat_island_c, 1) + '°C</span>' +
    '<span class="verde">' + esc(t("greenCover")) + ': ' + num(d.green_cover_pct, 0) + '%</span>' +
    '</button>').join("");
  map.querySelectorAll(".tile").forEach(el => el.onclick = () => {
    selected = data.districts.find(d => d.name === el.dataset.name) || null;
    render();
  });
  const d = selected;
  document.getElementById("d-name").textContent = d ? d.name : "—";
  document.getElementById("d-temp").textContent = d ? "+" + num(d.heat_island_c, 1) + "°C" : "—";
  document.getElementById("d-heat").textContent = d ? "+" + num(d.heat_island_c, 1) + "°C" : "—";
  document.getElementById("d-green").textContent = d ? num(d.green_cover_pct, 0) + "%" : "—";
  document.getElementById("d-flood").innerHTML = d
    ? d.flood_risk + ' <span class="pill ' + d.flood_band + '">' + esc(t("flood_" + d.flood_band)) + "</span>"
    : "—";
  document.getElementById("d-pop").textContent = d ? num(d.population, 0) : "—";
  document.getElementById("d-albedo").textContent = d ? num(d.albedo, 2) : "—";
  const s = data.stats;
  document.getElementById("s-count").textContent = num(s.count, 0);
  document.getElementById("s-heat").textContent = "+" + num(s.avg_heat_c, 2) + "°C";
  document.getElementById("s-green").textContent = num(s.avg_green_pct, 1) + "%";
  document.getElementById("s-pop").textContent = num(s.total_population, 0);
  document.getElementById("s-hot").textContent = s.hottest || "—";
  document.getElementById("result").textContent = data.districts.length
    ? t("resultCount").replace("{n}", data.districts.length)
    : t("noResults");
}

function applyLang(next){
  lang = I18N[next] ? next : "en";
  localStorage.setItem("ara1017-lang", lang);
  document.documentElement.lang = LANG_TAGS[lang];
  document.title = "ARA 1017 — " + t("title");
  document.querySelectorAll("[data-i18n]").forEach(el => { el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll(".langs button").forEach(b =>
    b.classList.toggle("on", b.dataset.lang === lang));
  render();
}
document.querySelectorAll(".langs button").forEach(b =>
  b.onclick = () => applyLang(b.dataset.lang));

const inHeat = document.getElementById("in-heat"), inGreen = document.getElementById("in-green");
function syncLabels(){
  document.getElementById("v-heat").textContent = num(parseFloat(inHeat.value), 1);
  document.getElementById("v-green").textContent = inGreen.value;
}
inHeat.oninput = syncLabels; inGreen.oninput = syncLabels;

async function query(body){
  try {
    const r = await fetch("/api/map", {method:"POST",
      headers:{"Content-Type":"application/json"}, body: JSON.stringify(body)});
    const d = await r.json();
    if (!r.ok || d.erro) throw new Error(d.erro || r.status);
    data = d;
    if (!selected || !data.districts.some(x => x.name === selected.name))
      selected = data.districts[0] || null;
    render();
  } catch (e) {
    document.getElementById("result").textContent = t("errorPrefix") + e.message;
  }
}
document.getElementById("btn-apply").onclick = () => query({
  min_heat: parseFloat(inHeat.value),
  max_green: parseFloat(inGreen.value),
  sort_by: document.getElementById("in-sort").value,
  descending: true
});
document.getElementById("btn-reset").onclick = () => {
  inHeat.value = 0; inGreen.value = 100;
  document.getElementById("in-sort").value = "heat";
  syncLabels(); query({});
};

applyLang(lang); syncLabels();
fetch("/api/demo").then(r => r.json()).then(d => {
  data = d; selected = data.districts[0] || null; render();
}).catch(e => {
  document.getElementById("result").textContent = t("errorPrefix") + e.message;
});
</script></body></html>
"##;
