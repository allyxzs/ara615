//! Servidor local do ARA 615 — somente 127.0.0.1:6150, sem rede externa.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;

use crate::core::{
    demo_json, escapar_json, ler_relatorios, resumir_metricas, Momento, REFERENCIA_DEMO,
};
use crate::web::PAGINA;
use crate::PORTA;

pub fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn dados_demo() -> Result<String, String> {
    let relatorios = ler_relatorios(
        &std::fs::read_to_string(raiz().join("exemplo/relatorios.conf"))
            .map_err(|e| e.to_string())?,
    )?;
    let resumos = resumir_metricas(
        &std::fs::read_to_string(raiz().join("exemplo/metricas.csv"))
            .map_err(|e| e.to_string())?,
    )?;
    Ok(demo_json(&relatorios, &resumos, Momento::analisar(REFERENCIA_DEMO)?))
}

/// Extrai um campo string de um JSON simples (sem crates externas).
pub fn campo_json(corpo: &str, campo: &str) -> Option<String> {
    let padrao = format!("\"{campo}\"");
    let inicio = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut saida = String::new();
    let mut caracteres = resto.chars();
    while let Some(c) = caracteres.next() {
        match c {
            '"' => return Some(saida),
            '\\' => match caracteres.next()? {
                'n' => saida.push('\n'),
                't' => saida.push('\t'),
                'r' => saida.push('\r'),
                outro => saida.push(outro),
            },
            outro => saida.push(outro),
        }
    }
    None
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

pub fn tratar(mut fluxo: TcpStream) {
    let mut buffer = [0u8; 65536];
    let lidos = fluxo.read(&mut buffer).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buffer[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("");
    match (metodo, caminho) {
        ("GET", "/") | ("GET", "/index.html") => {
            responder(&mut fluxo, "200 OK", "text/html", PAGINA)
        }
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json",
            &format!("{{\"status\":\"ok\",\"agente\":\"ara615\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => match dados_demo() {
            Ok(json) => responder(&mut fluxo, "200 OK", "application/json", &json),
            Err(erro) => responder(
                &mut fluxo,
                "500 Internal Server Error",
                "application/json",
                &format!("{{\"erro\":\"{}\"}}", escapar_json(&erro)),
            ),
        },
        ("POST", "/api/agenda") => {
            let resultado = (|| -> Result<String, String> {
                let texto = campo_json(corpo, "relatorios")
                    .ok_or("campo relatorios ausente")?;
                let referencia_txt = campo_json(corpo, "referencia")
                    .unwrap_or_else(|| REFERENCIA_DEMO.to_string());
                let relatorios = ler_relatorios(&texto)?;
                let resumos = resumir_metricas(
                    &std::fs::read_to_string(raiz().join("exemplo/metricas.csv"))
                        .map_err(|e| e.to_string())?,
                )?;
                Ok(demo_json(&relatorios, &resumos, Momento::analisar(&referencia_txt)?))
            })();
            match resultado {
                Ok(json) => responder(&mut fluxo, "200 OK", "application/json", &json),
                Err(erro) => responder(
                    &mut fluxo,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"erro\":\"{}\"}}", escapar_json(&erro)),
                ),
            }
        }
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 615 em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        match fluxo {
            Ok(fluxo) => {
                std::thread::spawn(move || tratar(fluxo));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
