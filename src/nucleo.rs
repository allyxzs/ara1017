//! Core: a fixed set of fictional urban districts and their microclimates.
//! Queries filter/sort them and compute aggregate statistics. All data is
//! invented demonstration data — it describes no real city.

use crate::json::{self, Valor};

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 10170;
/// Fixed reference date for the deterministic demo.
pub const DATA_REFERENCIA: &str = "2026-12-17";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Distrito {
    pub nome: &'static str,
    /// Urban heat-island intensity, °C above the rural surroundings.
    pub calor_c: f64,
    /// Tree/green cover, percent of district area.
    pub verde_pct: f64,
    /// Flood risk index, 0–100.
    pub enchente: u32,
    pub populacao: u64,
    /// Surface albedo, 0–1 (higher reflects more sunlight).
    pub albedo: f64,
}

/// The eight fictional districts of the demonstration city.
pub const DISTRITOS: [Distrito; 8] = [
    Distrito { nome: "Polo Industrial", calor_c: 7.4, verde_pct: 5.0, enchente: 29, populacao: 9_800, albedo: 0.15 },
    Distrito { nome: "Centro Velho", calor_c: 6.8, verde_pct: 8.0, enchente: 42, populacao: 48_200, albedo: 0.18 },
    Distrito { nome: "Estação Norte", calor_c: 6.1, verde_pct: 10.0, enchente: 51, populacao: 39_800, albedo: 0.19 },
    Distrito { nome: "Porto Seco", calor_c: 5.9, verde_pct: 12.0, enchente: 35, populacao: 31_500, albedo: 0.22 },
    Distrito { nome: "Morro do Vidro", calor_c: 4.7, verde_pct: 19.0, enchente: 18, populacao: 22_100, albedo: 0.24 },
    Distrito { nome: "Várzea Baixa", calor_c: 3.4, verde_pct: 28.0, enchente: 88, populacao: 27_400, albedo: 0.26 },
    Distrito { nome: "Jardim Córrego", calor_c: 2.3, verde_pct: 47.0, enchente: 67, populacao: 15_600, albedo: 0.29 },
    Distrito { nome: "Parque das Figueiras", calor_c: 1.6, verde_pct: 64.0, enchente: 22, populacao: 18_900, albedo: 0.31 },
];

#[derive(Debug, Clone, PartialEq)]
pub struct Consulta {
    pub min_heat: Option<f64>,
    pub max_green: Option<f64>,
    pub min_flood: Option<f64>,
    pub sort_by: String,
    pub descending: bool,
    pub limit: Option<usize>,
}

impl Default for Consulta {
    fn default() -> Self {
        Consulta {
            min_heat: None,
            max_green: None,
            min_flood: None,
            sort_by: "heat".to_string(),
            descending: true,
            limit: None,
        }
    }
}

pub const ORDENACOES: [&str; 6] = ["heat", "green", "flood", "population", "albedo", "name"];

fn numero(mapa: &std::collections::BTreeMap<String, Valor>, chave: &str) -> Result<Option<f64>, String> {
    match mapa.get(chave) {
        None => Ok(None),
        Some(Valor::Numero(n)) => Ok(Some(*n)),
        Some(_) => Err(format!("\"{chave}\" must be a number")),
    }
}

/// Parses a flat JSON query such as
/// `{"min_heat":5.0,"max_green":15,"sort_by":"heat","descending":true}`.
/// An empty body means the default query (all districts, hottest first).
pub fn parse_consulta(texto: &str) -> Result<Consulta, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Ok(Consulta::default());
    }
    let mapa = json::parse_objeto(texto)?;
    let mut c = Consulta::default();
    c.min_heat = numero(&mapa, "min_heat")?;
    c.max_green = numero(&mapa, "max_green")?;
    c.min_flood = numero(&mapa, "min_flood")?;
    if let Some(v) = mapa.get("sort_by") {
        match v {
            Valor::Texto(s) if ORDENACOES.contains(&s.as_str()) => c.sort_by = s.clone(),
            Valor::Texto(s) => {
                return Err(format!(
                    "unknown sort_by {s:?}; use one of {}",
                    ORDENACOES.join(", ")
                ))
            }
            _ => return Err("\"sort_by\" must be a string".to_string()),
        }
    }
    if let Some(v) = mapa.get("descending") {
        match v {
            Valor::Bool(b) => c.descending = *b,
            _ => return Err("\"descending\" must be true or false".to_string()),
        }
    }
    if let Some(n) = numero(&mapa, "limit")? {
        if n < 0.0 || n.fract() != 0.0 {
            return Err("\"limit\" must be a non-negative integer".to_string());
        }
        c.limit = Some(n as usize);
    }
    for chave in mapa.keys() {
        if !matches!(
            chave.as_str(),
            "min_heat" | "max_green" | "min_flood" | "sort_by" | "descending" | "limit"
        ) {
            return Err(format!("unknown query field {chave:?}"));
        }
    }
    Ok(c)
}

/// Applies the filters and ordering. Ties break by district name so the
/// result is fully deterministic.
pub fn consultar(c: &Consulta) -> Vec<Distrito> {
    let mut lista: Vec<Distrito> = DISTRITOS
        .iter()
        .copied()
        .filter(|d| c.min_heat.map_or(true, |m| d.calor_c >= m))
        .filter(|d| c.max_green.map_or(true, |m| d.verde_pct <= m))
        .filter(|d| c.min_flood.map_or(true, |m| (d.enchente as f64) >= m))
        .collect();
    let chave = |d: &Distrito| -> f64 {
        match c.sort_by.as_str() {
            "green" => d.verde_pct,
            "flood" => d.enchente as f64,
            "population" => d.populacao as f64,
            "albedo" => d.albedo,
            _ => d.calor_c,
        }
    };
    lista.sort_by(|a, b| {
        let ordem = if c.sort_by == "name" {
            a.nome.cmp(b.nome)
        } else {
            chave(a).partial_cmp(&chave(b)).unwrap_or(std::cmp::Ordering::Equal)
        };
        let ordem = if c.descending { ordem.reverse() } else { ordem };
        ordem.then_with(|| a.nome.cmp(b.nome))
    });
    if let Some(limite) = c.limit {
        lista.truncate(limite);
    }
    lista
}

#[derive(Debug, Clone, PartialEq)]
pub struct Estatisticas {
    pub total: usize,
    pub calor_medio_c: f64,
    pub verde_medio_pct: f64,
    pub populacao_total: u64,
    pub mais_quente: Option<&'static str>,
    pub mais_verde: Option<&'static str>,
    pub maior_enchente: Option<&'static str>,
    /// Heat-island intensity weighted by population (exposure).
    pub calor_ponderado_c: f64,
}

pub fn estatisticas(lista: &[Distrito]) -> Estatisticas {
    if lista.is_empty() {
        return Estatisticas {
            total: 0,
            calor_medio_c: 0.0,
            verde_medio_pct: 0.0,
            populacao_total: 0,
            mais_quente: None,
            mais_verde: None,
            maior_enchente: None,
            calor_ponderado_c: 0.0,
        };
    }
    let n = lista.len() as f64;
    let populacao_total: u64 = lista.iter().map(|d| d.populacao).sum();
    let ponderado: f64 = lista.iter().map(|d| d.calor_c * d.populacao as f64).sum();
    Estatisticas {
        total: lista.len(),
        calor_medio_c: lista.iter().map(|d| d.calor_c).sum::<f64>() / n,
        verde_medio_pct: lista.iter().map(|d| d.verde_pct).sum::<f64>() / n,
        populacao_total,
        mais_quente: lista
            .iter()
            .max_by(|a, b| a.calor_c.partial_cmp(&b.calor_c).unwrap())
            .map(|d| d.nome),
        mais_verde: lista
            .iter()
            .max_by(|a, b| a.verde_pct.partial_cmp(&b.verde_pct).unwrap())
            .map(|d| d.nome),
        maior_enchente: lista.iter().max_by_key(|d| d.enchente).map(|d| d.nome),
        calor_ponderado_c: if populacao_total > 0 {
            ponderado / populacao_total as f64
        } else {
            0.0
        },
    }
}

/// Flood-risk band used by the page and the CLI: low / moderate / high.
pub fn faixa_enchente(risco: u32) -> &'static str {
    match risco {
        0..=33 => "low",
        34..=66 => "moderate",
        _ => "high",
    }
}

fn fmt_num(n: f64) -> String {
    // One decimal is exact for every stored value; averages keep two.
    let s = format!("{n:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s.is_empty() || s == "-0" {
        "0".to_string()
    } else {
        s
    }
}

fn distrito_json(d: &Distrito) -> String {
    format!(
        "{{\"name\":{},\"heat_island_c\":{},\"green_cover_pct\":{},\"flood_risk\":{},\"flood_band\":{},\"population\":{},\"albedo\":{}}}",
        json::texto(d.nome),
        fmt_num(d.calor_c),
        fmt_num(d.verde_pct),
        d.enchente,
        json::texto(faixa_enchente(d.enchente)),
        d.populacao,
        fmt_num(d.albedo),
    )
}

fn opcional_texto(v: Option<&str>) -> String {
    match v {
        Some(s) => json::texto(s),
        None => "null".to_string(),
    }
}

/// Full JSON answer for a query: districts + aggregate statistics.
pub fn mapa_json(c: &Consulta) -> String {
    let lista = consultar(c);
    let e = estatisticas(&lista);
    let distritos: Vec<String> = lista.iter().map(distrito_json).collect();
    format!(
        "{{\"agent\":\"ara1017\",\"reference_date\":\"{DATA_REFERENCIA}\",\"fictional_data\":true,\
         \"query\":{{\"min_heat\":{},\"max_green\":{},\"min_flood\":{},\"sort_by\":{},\"descending\":{},\"limit\":{}}},\
         \"districts\":[{}],\
         \"stats\":{{\"count\":{},\"avg_heat_c\":{},\"avg_green_pct\":{},\"total_population\":{},\
         \"hottest\":{},\"greenest\":{},\"highest_flood_risk\":{},\"population_weighted_heat_c\":{}}}}}",
        c.min_heat.map_or("null".into(), fmt_num),
        c.max_green.map_or("null".into(), fmt_num),
        c.min_flood.map_or("null".into(), fmt_num),
        json::texto(&c.sort_by),
        c.descending,
        c.limit.map_or("null".into(), |n| n.to_string()),
        distritos.join(","),
        e.total,
        fmt_num(e.calor_medio_c),
        fmt_num(e.verde_medio_pct),
        e.populacao_total,
        opcional_texto(e.mais_quente),
        opcional_texto(e.mais_verde),
        opcional_texto(e.maior_enchente),
        fmt_num(e.calor_ponderado_c),
    )
}

/// Deterministic offline demo: every district, hottest first.
pub fn demo_json() -> String {
    mapa_json(&Consulta::default())
}

const DEMO_TEXTOS: [(&str, [&str; 9]); 3] = [
    ("en", [
        "ARA 1017 — Urban Climate Atlas (fictional demonstration city)",
        "reference date",
        "district",
        "heat island",
        "green",
        "flood risk",
        "population",
        "districts · average heat island",
        "hottest",
    ]),
    ("pt", [
        "ARA 1017 — Atlas de Clima Urbano (cidade fictícia de demonstração)",
        "data de referência",
        "distrito",
        "ilha de calor",
        "verde",
        "risco de enchente",
        "população",
        "distritos · ilha de calor média",
        "mais quente",
    ]),
    ("es", [
        "ARA 1017 — Atlas de Clima Urbano (ciudad ficticia de demostración)",
        "fecha de referencia",
        "distrito",
        "isla de calor",
        "verde",
        "riesgo de inundación",
        "población",
        "distritos · isla de calor media",
        "más caliente",
    ]),
];

/// Human-readable demo table in en/pt/es (English is the default).
pub fn demo_texto(lang: &str) -> String {
    let t = &DEMO_TEXTOS
        .iter()
        .find(|(codigo, _)| *codigo == lang)
        .unwrap_or(&DEMO_TEXTOS[0])
        .1;
    let lista = consultar(&Consulta::default());
    let e = estatisticas(&lista);
    let mut out = format!("{}\n{}: {}\n\n", t[0], t[1], DATA_REFERENCIA);
    out.push_str(&format!(
        "{:<24} {:>12} {:>7} {:>14} {:>11} {:>7}\n",
        t[2], t[3], t[4], t[5], t[6], "albedo"
    ));
    for d in &lista {
        out.push_str(&format!(
            "{:<24} {:>10.1}°C {:>6.0}% {:>14} {:>11} {:>7.2}\n",
            d.nome, d.calor_c, d.verde_pct, d.enchente, d.populacao, d.albedo
        ));
    }
    out.push_str(&format!(
        "\n{} {} · {:.2}°C · {}: {}",
        e.total,
        t[7],
        e.calor_medio_c,
        t[8],
        e.mais_quente.unwrap_or("-")
    ));
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn oito_distritos_ficticios() {
        assert_eq!(DISTRITOS.len(), 8);
        assert!(DISTRITOS.iter().all(|d| (0.0..=1.0).contains(&d.albedo)));
        assert!(DISTRITOS.iter().all(|d| d.enchente <= 100));
    }

    #[test]
    fn padrao_mais_quente_primeiro() {
        let lista = consultar(&Consulta::default());
        assert_eq!(lista[0].nome, "Polo Industrial");
        assert_eq!(lista.last().unwrap().nome, "Parque das Figueiras");
    }

    #[test]
    fn filtro_calor_e_verde() {
        let c = parse_consulta("{\"min_heat\":5.0,\"max_green\":15}").unwrap();
        let nomes: Vec<&str> = consultar(&c).iter().map(|d| d.nome).collect();
        assert_eq!(
            nomes,
            ["Polo Industrial", "Centro Velho", "Estação Norte", "Porto Seco"]
        );
    }

    #[test]
    fn ordenacoes_e_limite() {
        let c = parse_consulta("{\"sort_by\":\"green\",\"descending\":false,\"limit\":2}").unwrap();
        let nomes: Vec<&str> = consultar(&c).iter().map(|d| d.nome).collect();
        assert_eq!(nomes, ["Polo Industrial", "Centro Velho"]);
        let c = parse_consulta("{\"sort_by\":\"flood\"}").unwrap();
        assert_eq!(consultar(&c)[0].nome, "Várzea Baixa");
    }

    #[test]
    fn consulta_invalida_erro() {
        assert!(parse_consulta("{\"sort_by\":\"chuva\"}").is_err());
        assert!(parse_consulta("{\"vento\":3}").is_err());
        assert!(parse_consulta("{\"min_heat\":\"alto\"}").is_err());
        assert!(parse_consulta("não é json").is_err());
    }

    #[test]
    fn estatisticas_conferidas() {
        let e = estatisticas(&consultar(&Consulta::default()));
        assert_eq!(e.total, 8);
        assert_eq!(e.populacao_total, 213_300);
        assert!((e.calor_medio_c - 4.775).abs() < 1e-9);
        assert_eq!(e.mais_quente, Some("Polo Industrial"));
        assert_eq!(e.mais_verde, Some("Parque das Figueiras"));
        assert_eq!(e.maior_enchente, Some("Várzea Baixa"));
    }

    #[test]
    fn faixas_de_enchente() {
        assert_eq!(faixa_enchente(10), "low");
        assert_eq!(faixa_enchente(50), "moderate");
        assert_eq!(faixa_enchente(88), "high");
    }
}
