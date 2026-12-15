//! CLI do ARA 615 — Relatórios Programados.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::ExitCode;

use ara615::core::{
    agenda, boletim, ler_relatorios, mascara_destino, mascara_segredo, resumir_metricas,
    Momento, REFERENCIA_DEMO,
};
use ara615::grafico::grafico_svg;
use ara615::server::{raiz, servir};
use ara615::{PORTA, VERSAO};

fn ajuda() {
    println!(
        "ara615 {VERSAO} — Relatórios Programados (local, sem nuvem)\n\n\
         USO:\n  ara615 [demo]\n  ara615 agenda [--relatorios ARQ] [--referencia \"AAAA-MM-DD HH:MM\"] [--quantidade N]\n  \
         ara615 boletim [--relatorios ARQ] [--metricas ARQ] [--referencia \"AAAA-MM-DD HH:MM\"]\n  \
         ara615 grafico [ARQUIVO]\n  ara615 serve [--porta {PORTA}]\n  \
         ara615 enviar --url http://SEU-SERVICO/... [--token-env VAR] [--relatorios ARQ] [--metricas ARQ]\n  \
         ara615 --version | --help\n\n\
         A demo e os testes são 100% offline. O comando enviar só acessa a rede\n\
         com a URL que você indicar; sem --url, nada é enviado."
    );
}

struct Opcoes {
    relatorios: PathBuf,
    metricas: PathBuf,
    referencia: Momento,
    quantidade: usize,
    porta: u16,
    url: Option<String>,
    token_env: Option<String>,
    arquivo: Option<String>,
}

fn analisar_opcoes(args: &[String]) -> Result<Opcoes, String> {
    let mut opcoes = Opcoes {
        relatorios: raiz().join("exemplo/relatorios.conf"),
        metricas: raiz().join("exemplo/metricas.csv"),
        referencia: Momento::analisar(REFERENCIA_DEMO)?,
        quantidade: 1,
        porta: PORTA,
        url: None,
        token_env: None,
        arquivo: None,
    };
    let mut i = 0;
    while i < args.len() {
        let valor = |i: &mut usize| -> Result<String, String> {
            *i += 1;
            args.get(*i).cloned().ok_or_else(|| "faltou valor da opção".to_string())
        };
        match args[i].as_str() {
            "--relatorios" => opcoes.relatorios = PathBuf::from(valor(&mut i)?),
            "--metricas" => opcoes.metricas = PathBuf::from(valor(&mut i)?),
            "--referencia" => opcoes.referencia = Momento::analisar(&valor(&mut i)?)?,
            "--quantidade" => {
                opcoes.quantidade = valor(&mut i)?.parse().map_err(|_| "quantidade inválida")?
            }
            "--porta" => opcoes.porta = valor(&mut i)?.parse().map_err(|_| "porta inválida")?,
            "--url" => opcoes.url = Some(valor(&mut i)?),
            "--token-env" => opcoes.token_env = Some(valor(&mut i)?),
            outro if !outro.starts_with("--") => opcoes.arquivo = Some(outro.to_string()),
            outro => return Err(format!("opção desconhecida: {outro}")),
        }
        i += 1;
    }
    Ok(opcoes)
}

fn carregar(opcoes: &Opcoes) -> Result<(Vec<ara615::core::Relatorio>, Vec<ara615::core::ResumoMetrica>), String> {
    let relatorios = ler_relatorios(
        &std::fs::read_to_string(&opcoes.relatorios)
            .map_err(|e| format!("{}: {e}", opcoes.relatorios.display()))?,
    )?;
    let resumos = resumir_metricas(
        &std::fs::read_to_string(&opcoes.metricas)
            .map_err(|e| format!("{}: {e}", opcoes.metricas.display()))?,
    )?;
    Ok((relatorios, resumos))
}

fn imprimir_demo(opcoes: &Opcoes) -> Result<(), String> {
    let (relatorios, resumos) = carregar(opcoes)?;
    let ativos = relatorios.iter().filter(|r| r.ativo).count();
    println!(
        "ARA 615 · Relatórios Programados — referência {} ({}) · simulação local, sem envio real",
        opcoes.referencia,
        opcoes.referencia.nome_dia_semana()
    );
    println!("relatórios: {} ({} ativos)", relatorios.len(), ativos);
    for (quando, relatorio) in agenda(&relatorios, opcoes.referencia) {
        println!(
            "  {} ({}) {} [{}] → {} ({})",
            quando,
            quando.nome_dia_semana(),
            relatorio.nome,
            relatorio.descrever_frequencia(),
            mascara_destino(&relatorio.destino),
            relatorio.canal
        );
    }
    for resumo in &resumos {
        println!(
            "  métrica {}: soma {} · média {} · variação {:+.1}%",
            resumo.metrica,
            ara615::core::numero(resumo.soma),
            ara615::core::numero(resumo.media),
            resumo.variacao_pct
        );
    }
    Ok(())
}

/// POST HTTP simples (só stdlib, sem TLS) para a URL indicada pelo usuário.
fn enviar(opcoes: &Opcoes) -> Result<(), String> {
    let url = opcoes.url.as_deref().ok_or(
        "nada enviado: informe --url com o endereço do seu serviço. \
         A demo e os testes nunca acessam a rede.",
    )?;
    let resto = url.strip_prefix("http://").ok_or(
        "só http:// é suportado pela stdlib sem crates; use um webhook local ou um túnel seu",
    )?;
    let (autoridade, caminho) = match resto.split_once('/') {
        Some((a, c)) => (a, format!("/{c}")),
        None => (resto, "/".to_string()),
    };
    let (relatorios, resumos) = carregar(opcoes)?;
    let texto = boletim(&relatorios, &resumos, opcoes.referencia);
    let token = opcoes
        .token_env
        .as_deref()
        .and_then(|nome| std::env::var(nome).ok())
        .unwrap_or_default();
    let mut fluxo = TcpStream::connect(autoridade).map_err(|e| format!("conexão: {e}"))?;
    let pedido = format!(
        "POST {caminho} HTTP/1.1\r\nHost: {autoridade}\r\nContent-Type: text/plain; charset=utf-8\r\n{}\
         Content-Length: {}\r\nConnection: close\r\n\r\n{texto}",
        if token.is_empty() {
            String::new()
        } else {
            format!("Authorization: Bearer {token}\r\n")
        },
        texto.len()
    );
    fluxo.write_all(pedido.as_bytes()).map_err(|e| e.to_string())?;
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).map_err(|e| e.to_string())?;
    let status = resposta.lines().next().unwrap_or("sem resposta");
    println!(
        "boletim enviado para a URL indicada ({status}; token {})",
        if token.is_empty() { "ausente".to_string() } else { mascara_segredo(&token) }
    );
    Ok(())
}

fn executar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(String::as_str).unwrap_or("demo");
    match comando {
        "--version" | "-V" => println!("ara615 {VERSAO}"),
        "--help" | "-h" | "ajuda" => ajuda(),
        "demo" => imprimir_demo(&analisar_opcoes(&args[1..])?)?,
        "agenda" => {
            let opcoes = analisar_opcoes(&args[1..])?;
            let (relatorios, _) = carregar(&opcoes)?;
            for relatorio in relatorios.iter().filter(|r| r.ativo) {
                for quando in relatorio.proximas(opcoes.referencia, opcoes.quantidade.max(1)) {
                    println!(
                        "{} ({}) {} → {} ({})",
                        quando,
                        quando.nome_dia_semana(),
                        relatorio.nome,
                        mascara_destino(&relatorio.destino),
                        relatorio.canal
                    );
                }
            }
        }
        "boletim" => {
            let opcoes = analisar_opcoes(&args[1..])?;
            let (relatorios, resumos) = carregar(&opcoes)?;
            print!("{}", boletim(&relatorios, &resumos, opcoes.referencia));
        }
        "grafico" => {
            let opcoes = analisar_opcoes(&args[1..])?;
            let (_, resumos) = carregar(&opcoes)?;
            let destino = opcoes
                .arquivo
                .map(PathBuf::from)
                .unwrap_or_else(|| raiz().join("assets/grafico.svg"));
            if let Some(pai) = destino.parent() {
                std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
            }
            std::fs::write(&destino, grafico_svg(&resumos, &opcoes.referencia.to_string()))
                .map_err(|e| e.to_string())?;
            println!("gráfico escrito em {}", destino.display());
        }
        "serve" => {
            let opcoes = analisar_opcoes(&args[1..])?;
            servir(opcoes.porta).map_err(|e| e.to_string())?;
        }
        "enviar" => enviar(&analisar_opcoes(&args[1..])?)?,
        outro => return Err(format!("comando desconhecido: {outro} (veja --help)")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match executar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("erro: {erro}");
            ExitCode::FAILURE
        }
    }
}
