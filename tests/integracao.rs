use ara1017::{grafico, json, nucleo, web};
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn demo_json_valores_conferidos() {
    let d = nucleo::demo_json();
    assert!(d.contains("\"fictional_data\":true"), "{d}");
    assert!(d.contains("\"count\":8"), "{d}");
    assert!(d.contains("\"total_population\":213300"), "{d}");
    assert!(d.contains("\"hottest\":\"Polo Industrial\""), "{d}");
    assert!(d.contains("\"greenest\":\"Parque das Figueiras\""), "{d}");
    assert!(d.contains("\"highest_flood_risk\":\"Várzea Baixa\""), "{d}");
    // Deterministic: same bytes every time.
    assert_eq!(d, nucleo::demo_json());
}

#[test]
fn consulta_do_exemplo() {
    let texto = std::fs::read_to_string(raiz().join("exemplo/consulta.json")).unwrap();
    let c = nucleo::parse_consulta(&texto).unwrap();
    let nomes: Vec<&str> = nucleo::consultar(&c).iter().map(|d| d.nome).collect();
    assert_eq!(
        nomes,
        ["Polo Industrial", "Centro Velho", "Estação Norte", "Porto Seco"]
    );
    let saida = nucleo::mapa_json(&c);
    assert!(saida.contains("\"count\":4"), "{saida}");
}

#[test]
fn demo_texto_tres_idiomas() {
    assert!(nucleo::demo_texto("en").contains("Urban Climate Atlas"));
    assert!(nucleo::demo_texto("pt").contains("Atlas de Clima Urbano"));
    assert!(nucleo::demo_texto("pt").contains("ilha de calor"));
    assert!(nucleo::demo_texto("es").contains("isla de calor"));
    assert!(nucleo::demo_texto("es").contains("riesgo de inundación"));
    for lang in ["en", "pt", "es"] {
        assert!(nucleo::demo_texto(lang).contains("Polo Industrial"));
        assert!(nucleo::demo_texto(lang).contains("2026-12-17"));
    }
}

#[test]
fn json_objeto_plano_e_escapes() {
    let m = json::parse_objeto("{\"a\":\"oi \\\"mundo\\\"\",\"n\":42,\"b\":true}").unwrap();
    assert_eq!(m["a"], json::Valor::Texto("oi \"mundo\"".to_string()));
    assert_eq!(m["n"], json::Valor::Numero(42.0));
    assert_eq!(m["b"], json::Valor::Bool(true));
    assert!(json::parse_objeto("not json").is_err());
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("ARA 1017"));
    assert!(g.contains("+7.4°C"));
    assert!(g.contains("#ff5a1f")); // orange end of the thermal scale
    assert!(g.contains("#ff2e7e")); // magenta
}

/// Extracts the quoted keys of one I18N dictionary block from the page.
fn chaves_i18n(marcador: &str, fim: &str) -> BTreeSet<String> {
    let pagina = web::PAGINA;
    let inicio = pagina.find(marcador).expect("dictionary present") + marcador.len();
    let resto = &pagina[inicio..];
    let bloco = &resto[..resto.find(fim).expect("dictionary end")];
    let mut chaves = BTreeSet::new();
    let mut chars = bloco.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            let mut chave = String::new();
            for c in chars.by_ref() {
                if c == '"' {
                    break;
                }
                chave.push(c);
            }
            // A key is a quoted string immediately followed by ':'.
            let mut copia = chars.clone();
            if copia.next() == Some(':') {
                chaves.insert(chave);
            }
        }
    }
    chaves
}

#[test]
fn pagina_trilingue_chaves_equivalentes() {
    let en = chaves_i18n("\nen: {", "\npt: {");
    let pt = chaves_i18n("\npt: {", "\nes: {");
    let es = chaves_i18n("\nes: {", "\n};");
    assert!(en.len() >= 30, "only {} keys", en.len());
    assert_eq!(en, pt, "en/pt key sets differ");
    assert_eq!(en, es, "en/es key sets differ");
    for chave in ["title", "mapTitle", "apply", "noResults", "footer"] {
        assert!(en.contains(chave), "missing key {chave}");
    }
}

#[test]
fn pagina_seletor_localstorage_e_ingles_padrao() {
    let p = web::PAGINA;
    for trecho in [
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "localStorage.getItem(\"ara1017-lang\")",
        "localStorage.setItem(\"ara1017-lang\"",
        "|| \"en\"", // English is the default without a saved preference
        "document.documentElement.lang",
        "pt-BR",
        "flex-wrap:wrap", // mobile: nothing overflows in longer PT/ES text
        "minmax(148px,1fr)",
        "/api/demo",
        "/api/map",
        "class=\"map\"",
    ] {
        assert!(p.contains(trecho), "page is missing {trecho}");
    }
    assert!(p.starts_with("<!DOCTYPE html>\n<html lang=\"en\">"));
}

#[test]
fn readmes_tres_idiomas_linkados() {
    let en = std::fs::read_to_string(raiz().join("README.md")).unwrap();
    let pt = std::fs::read_to_string(raiz().join("README.pt-BR.md")).unwrap();
    let es = std::fs::read_to_string(raiz().join("README.es.md")).unwrap();
    for (nome, texto) in [("en", &en), ("pt", &pt), ("es", &es)] {
        for link in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(texto.contains(link), "{nome} README does not link {link}");
        }
        for trecho in ["assets/demo.gif", "assets/logo.svg", "assets/print.png", "assets/grafico.svg"] {
            assert!(texto.contains(trecho), "{nome} README is missing {trecho}");
        }
        assert!(texto.contains("127.0.0.1:10170"), "{nome} README port");
        assert!(texto.contains("/api/map"), "{nome} README API");
    }
    assert!(en.contains("fictional"), "EN honest-limits note");
    assert!(pt.contains("fictíc"), "PT honest-limits note");
    assert!(es.contains("fictic"), "ES honest-limits note");
}

fn pedido_http(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn api_health_demo_e_map() {
    let porta = 10171u16;
    let mut filho = std::process::Command::new(env!("CARGO_BIN_EXE_ara1017"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    // Wait for the listener (bounded).
    let mut pronto = false;
    for _ in 0..100 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            pronto = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(pronto, "server did not start on {porta}");

    let health = pedido_http(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(
        health.contains("{\"ok\":true,\"agente\":\"ara1017\",\"porta\":10170}"),
        "{health}"
    );

    let pagina = pedido_http(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Urban Climate Atlas"));
    assert!(pagina.contains("data-lang=\"es\""));

    let demo = pedido_http(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"count\":8"), "{demo}");

    let corpo = "{\"min_heat\":6.0,\"sort_by\":\"population\"}";
    let mapa = pedido_http(
        porta,
        &format!(
            "POST /api/map HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(mapa.contains("\"count\":3"), "{mapa}");
    assert!(mapa.contains("Centro Velho"), "{mapa}");

    let corpo_ruim = "{\"sort_by\":\"chuva\"}";
    let erro = pedido_http(
        porta,
        &format!(
            "POST /api/map HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo_ruim}",
            corpo_ruim.len()
        ),
    );
    assert!(erro.contains("400"), "{erro}");
    assert!(erro.contains("erro"), "{erro}");

    filho.kill().unwrap();
    let _ = filho.wait();
}
