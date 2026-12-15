use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;

use ara615::core::{
    agenda, boletim, ler_relatorios, mascara_destino, mascara_segredo, resumir_metricas,
    Frequencia, Momento,
};
use ara615::grafico::grafico_svg;
use ara615::server::{campo_json, dados_demo, tratar};

fn exemplo(nome: &str) -> String {
    let caminho = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("exemplo").join(nome);
    std::fs::read_to_string(caminho).unwrap()
}

fn referencia() -> Momento {
    Momento::analisar("2026-12-15 06:00").unwrap()
}

#[test]
fn calendario_civil() {
    let terca = referencia();
    assert_eq!(terca.nome_dia_semana(), "terça");
    assert_eq!(terca.somar_dias(6).to_string(), "2026-12-21 06:00");
    assert_eq!(terca.somar_dias(6).nome_dia_semana(), "segunda");
    assert_eq!(
        Momento::analisar("2024-02-29 23:59").unwrap().somar_dias(1).to_string(),
        "2024-03-01 23:59"
    );
    assert!(Momento::analisar("2026-02-30 10:00").is_err());
    assert!(Momento::analisar("2026-12-15 25:00").is_err());
}

#[test]
fn agenda_da_demo() {
    let relatorios = ler_relatorios(&exemplo("relatorios.conf")).unwrap();
    assert_eq!(relatorios.len(), 5);
    assert_eq!(relatorios.iter().filter(|r| r.ativo).count(), 4);
    let itens = agenda(&relatorios, referencia());
    let nomes: Vec<&str> = itens.iter().map(|(_, r)| r.nome.as_str()).collect();
    assert_eq!(
        nomes,
        ["resumo-vendas", "alertas-operacao", "estoque-semanal", "fechamento-mensal"]
    );
    assert_eq!(itens[0].0.to_string(), "2026-12-15 07:30");
    assert_eq!(itens[1].0.to_string(), "2026-12-15 18:45");
    assert_eq!(itens[2].0.to_string(), "2026-12-21 08:00"); // próxima segunda
    assert_eq!(itens[3].0.to_string(), "2027-01-01 09:00"); // mensal vira o ano
}

#[test]
fn proximas_execucoes() {
    let relatorios = ler_relatorios(&exemplo("relatorios.conf")).unwrap();
    let diario = &relatorios[0];
    assert!(matches!(diario.frequencia, Frequencia::Diaria));
    let proximas: Vec<String> = diario
        .proximas(referencia(), 3)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        proximas,
        ["2026-12-15 07:30", "2026-12-16 07:30", "2026-12-17 07:30"]
    );
    // No horário exato, a próxima é a do dia seguinte (estritamente depois).
    let no_horario = Momento::analisar("2026-12-15 07:30").unwrap();
    assert_eq!(diario.proxima(no_horario).to_string(), "2026-12-16 07:30");
}

#[test]
fn metricas_e_boletim() {
    let resumos = resumir_metricas(&exemplo("metricas.csv")).unwrap();
    assert_eq!(resumos.len(), 3);
    let vendas = resumos.iter().find(|r| r.metrica == "vendas").unwrap();
    assert_eq!(vendas.pontos, 7);
    assert_eq!(vendas.soma, 9920.0);
    assert_eq!(vendas.minimo, 1100.0);
    assert_eq!(vendas.maximo, 1750.0);
    assert!((vendas.variacao_pct - 45.833).abs() < 0.01);
    let pedidos = resumos.iter().find(|r| r.metrica == "pedidos").unwrap();
    assert_eq!(pedidos.soma, 342.0);
    let relatorios = ler_relatorios(&exemplo("relatorios.conf")).unwrap();
    let texto = boletim(&relatorios, &resumos, referencia());
    assert!(texto.contains("BOLETIM TELEGRÁFICO"));
    assert!(texto.contains("vendas: soma 9920"));
    assert!(texto.contains("nenhum envio real"));
    assert!(!texto.contains("equipe@vendas.example")); // destino mascarado
    assert!(texto.contains("e••••@vendas.example"));
}

#[test]
fn mascaras_e_validacoes() {
    assert_eq!(mascara_destino("equipe@vendas.example"), "e••••@vendas.example");
    assert_eq!(mascara_destino("#estoque-123456"), "#estoque-••••3456");
    assert_eq!(mascara_segredo("token-secreto-9876"), "••••9876");
    assert!(ler_relatorios("x|anual|07:00|-|email|a@b.example|f.csv|sim").is_err());
    assert!(ler_relatorios("x|mensal|07:00|31|email|a@b.example|f.csv|sim").is_err());
    assert!(ler_relatorios("x|diaria|25:00|-|email|a@b.example|f.csv|sim").is_err());
    assert!(ler_relatorios("x|diaria|07:00|-|fax|a@b.example|f.csv|sim").is_err());
    assert!(resumir_metricas("data,metrica,valor\n2026-13-01,vendas,10\n").is_err());
}

#[test]
fn grafico_deterministico() {
    let resumos = resumir_metricas(&exemplo("metricas.csv")).unwrap();
    let svg1 = grafico_svg(&resumos, "2026-12-15 06:00");
    let svg2 = grafico_svg(&resumos, "2026-12-15 06:00");
    assert_eq!(svg1, svg2);
    assert!(svg1.contains("soma 9920"));
}

#[test]
fn servidor_health_demo_e_agenda() {
    let json = dados_demo().unwrap();
    assert!(json.contains("\"ativos\":4"));
    assert!(json.contains("2026-12-15 07:30"));
    assert_eq!(
        campo_json("{\"relatorios\":\"a\\nb\",\"referencia\":\"2026-12-15 06:00\"}", "relatorios")
            .unwrap(),
        "a\nb"
    );
    // Sobe o tratador numa porta efêmera e confere /api/health.
    let ouvinte = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((fluxo, _)) = ouvinte.accept() {
            tratar(fluxo);
        }
    });
    let mut fluxo = std::net::TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo
        .write_all(b"GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
        .unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    assert!(resposta.contains("200 OK"));
    assert!(resposta.contains("\"agente\":\"ara615\""));
}
