//! Gráfico SVG determinístico (byte a byte) gerado pelo próprio agente.

use crate::core::{numero, ResumoMetrica};

pub fn grafico_svg(resumos: &[ResumoMetrica], referencia: &str) -> String {
    let vendas = resumos.iter().find(|r| r.metrica == "vendas").or_else(|| resumos.first());
    let mut linhas = vec![
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"360\" viewBox=\"0 0 720 360\">".to_string(),
        "<rect width=\"720\" height=\"360\" fill=\"#f5edd8\"/>".to_string(),
        "<text x=\"36\" y=\"42\" font-family=\"monospace\" font-size=\"20\" fill=\"#33261a\">ARA 615 · Relatórios Programados — boletim</text>".to_string(),
        format!(
            "<text x=\"36\" y=\"66\" font-family=\"monospace\" font-size=\"13\" fill=\"#7a6547\">referência {referencia} · simulação local, nenhum envio real</text>"
        ),
    ];
    if let Some(resumo) = vendas {
        linhas.push(format!(
            "<text x=\"36\" y=\"94\" font-family=\"monospace\" font-size=\"14\" fill=\"#33261a\">{} por dia · soma {} · variação {:+.1}%</text>",
            resumo.metrica,
            numero(resumo.soma),
            resumo.variacao_pct
        ));
        let maior = resumo.maximo.max(1.0);
        let largura_barra = 76;
        for (i, (data, valor)) in resumo.serie.iter().enumerate() {
            let altura = (170.0 * valor / maior).round() as i64;
            let x = 48 + i as i64 * (largura_barra + 14);
            let y = 292 - altura;
            linhas.push(format!(
                "<rect x=\"{x}\" y=\"{y}\" width=\"{largura_barra}\" height=\"{altura}\" fill=\"#8a3324\"/>"
            ));
            linhas.push(format!(
                "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"13\" fill=\"#33261a\" text-anchor=\"middle\">{}</text>",
                x + largura_barra / 2,
                y - 8,
                numero(*valor)
            ));
            linhas.push(format!(
                "<text x=\"{}\" y=\"312\" font-family=\"monospace\" font-size=\"12\" fill=\"#7a6547\" text-anchor=\"middle\">{}</text>",
                x + largura_barra / 2,
                &data[5..]
            ));
        }
    }
    linhas.push(
        "<text x=\"36\" y=\"344\" font-family=\"monospace\" font-size=\"12\" fill=\"#7a6547\">destinos mascarados · envio só com URL indicada pelo usuário</text>"
            .to_string(),
    );
    linhas.push("</svg>".to_string());
    linhas.join("\n") + "\n"
}
