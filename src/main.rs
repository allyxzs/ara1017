//! ARA 1017 — Urban Climate Atlas (CLI + local server on 127.0.0.1:10170).

use ara1017::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 1017 Urban Climate Atlas — heat, green cover and flood risk by district.
Fictional demonstration city: invented data, not an official source.

Usage: ara1017 <command> [options]

Commands:
  demo [--lang en|pt|es]        deterministic offline demo table
  map [QUERY.json]              districts + stats as JSON (default query
                                when no file: all districts, hottest first)
                                query fields: min_heat, max_green, min_flood,
                                sort_by (heat|green|flood|population|albedo|name),
                                descending, limit
  grafico [FILE]                writes assets/grafico.svg (or the given path)
  serve [--porta N]             web interface on 127.0.0.1:10170
  --version / --help

Demo, tests and CI are 100% offline. Nothing leaves your machine.
";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara1017\",\"porta\":10170}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo_json(),
        ),
        ("POST", "/api/map") => match nucleo::parse_consulta(&corpo) {
            Ok(consulta) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &nucleo::mapa_json(&consulta),
            ),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"route not found\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("could not open 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 1017 Urban Climate Atlas at http://127.0.0.1:{porta} (Ctrl+C to stop)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara1017 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            let lang = opcao(resto, "--lang").unwrap_or_else(|| "en".to_string());
            if !matches!(lang.as_str(), "en" | "pt" | "es") {
                return Err(format!("unknown --lang {lang:?}; use en, pt or es"));
            }
            println!("{}", nucleo::demo_texto(&lang));
            Ok(())
        }
        "map" => {
            let consulta = match resto.first() {
                Some(caminho) => {
                    let texto = std::fs::read_to_string(caminho)
                        .map_err(|e| format!("could not read {caminho}: {e}"))?;
                    nucleo::parse_consulta(&texto)?
                }
                None => nucleo::Consulta::default(),
            };
            println!("{}", nucleo::mapa_json(&consulta));
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("chart written to {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(nucleo::PORTA);
            servir(porta)
        }
        outro => Err(format!("unknown command: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}
