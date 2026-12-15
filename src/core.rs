//! Núcleo do ARA 615: agenda de relatórios e boletim a partir de métricas
//! locais. Nenhuma função aqui acessa a rede; o envio externo opcional vive
//! no binário e só acontece com URL indicada explicitamente pelo usuário.

use std::collections::BTreeMap;
use std::fmt;

/// Data/hora civil simples (sem fuso), suficiente para agendamento local.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Momento {
    pub ano: i32,
    pub mes: u32,
    pub dia: u32,
    pub hora: u32,
    pub minuto: u32,
}

pub fn bissexto(ano: i32) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

pub fn dias_no_mes(ano: i32, mes: u32) -> u32 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if bissexto(ano) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Dias desde 1970-01-01 (algoritmo civil de Howard Hinnant).
pub fn dias_desde_epoch(ano: i32, mes: u32, dia: u32) -> i64 {
    let a = if mes <= 2 { ano - 1 } else { ano } as i64;
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = ((mes + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + dia as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn data_de_dias(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((if mes <= 2 { y + 1 } else { y }) as i32, mes, dia)
}

impl Momento {
    pub fn novo(ano: i32, mes: u32, dia: u32, hora: u32, minuto: u32) -> Result<Self, String> {
        if !(1..=12).contains(&mes) || dia == 0 || dia > dias_no_mes(ano, mes) {
            return Err(format!("data inválida: {ano:04}-{mes:02}-{dia:02}"));
        }
        if hora > 23 || minuto > 59 {
            return Err(format!("hora inválida: {hora:02}:{minuto:02}"));
        }
        Ok(Self { ano, mes, dia, hora, minuto })
    }

    pub fn analisar(texto: &str) -> Result<Self, String> {
        let texto = texto.trim().replace('T', " ");
        let (data, hora) = match texto.split_once(' ') {
            Some((d, h)) => (d, h),
            None => (texto.as_str(), "00:00"),
        };
        let p: Vec<&str> = data.split('-').collect();
        let h: Vec<&str> = hora.split(':').collect();
        if p.len() != 3 || h.len() < 2 {
            return Err(format!("momento inválido: {texto:?} (use AAAA-MM-DD HH:MM)"));
        }
        let numero = |s: &str| s.parse::<i64>().map_err(|_| format!("número inválido: {s:?}"));
        Self::novo(
            numero(p[0])? as i32,
            numero(p[1])? as u32,
            numero(p[2])? as u32,
            numero(h[0])? as u32,
            numero(h[1])? as u32,
        )
    }

    pub fn dias(&self) -> i64 {
        dias_desde_epoch(self.ano, self.mes, self.dia)
    }

    /// 0 = segunda … 6 = domingo (1970-01-01 foi quinta-feira).
    pub fn dia_semana(&self) -> u32 {
        (self.dias() + 3).rem_euclid(7) as u32
    }

    pub fn nome_dia_semana(&self) -> &'static str {
        ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"]
            [self.dia_semana() as usize]
    }

    pub fn somar_dias(&self, dias: i64) -> Self {
        let (ano, mes, dia) = data_de_dias(self.dias() + dias);
        Self { ano, mes, dia, hora: self.hora, minuto: self.minuto }
    }

    pub fn com_hora(&self, hora: u32, minuto: u32) -> Self {
        Self { hora, minuto, ..*self }
    }
}

impl fmt::Display for Momento {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}",
            self.ano, self.mes, self.dia, self.hora, self.minuto
        )
    }
}

pub const REFERENCIA_DEMO: &str = "2026-12-15 06:00";

#[derive(Clone, Debug, PartialEq)]
pub enum Frequencia {
    Diaria,
    Semanal(u32), // 0 = segunda … 6 = domingo
    Mensal(u32),  // dia do mês, 1..=28
}

#[derive(Clone, Debug)]
pub struct Relatorio {
    pub nome: String,
    pub frequencia: Frequencia,
    pub hora: u32,
    pub minuto: u32,
    pub canal: String, // email | chat
    pub destino: String,
    pub fonte: String,
    pub ativo: bool,
}

pub fn mascara_destino(destino: &str) -> String {
    let destino = destino.trim();
    if let Some((local, dominio)) = destino.split_once('@') {
        let inicial: String = local.chars().take(1).collect();
        return format!("{inicial}••••@{dominio}");
    }
    // Canal de chat ou identificador: mantém o nome, mascara o número final.
    let corte = destino.rfind(|c: char| !c.is_ascii_digit());
    match corte {
        Some(i) if i + 1 < destino.len() => {
            let (nome, numero) = destino.split_at(i + 1);
            let final4: String = numero.chars().rev().take(4).collect::<String>()
                .chars().rev().collect();
            format!("{nome}••••{final4}")
        }
        _ => destino.to_string(),
    }
}

pub fn mascara_segredo(segredo: &str) -> String {
    let chars: Vec<char> = segredo.chars().collect();
    if chars.len() > 4 {
        format!("••••{}", chars[chars.len() - 4..].iter().collect::<String>())
    } else {
        "••••".to_string()
    }
}

fn dia_semana_numero(nome: &str) -> Option<u32> {
    match nome {
        "segunda" => Some(0),
        "terca" | "terça" => Some(1),
        "quarta" => Some(2),
        "quinta" => Some(3),
        "sexta" => Some(4),
        "sabado" | "sábado" => Some(5),
        "domingo" => Some(6),
        _ => None,
    }
}

/// Formato: nome|frequencia|hora|dia|canal|destino|fonte|ativo (uma por linha).
pub fn ler_relatorios(texto: &str) -> Result<Vec<Relatorio>, String> {
    let mut relatorios = Vec::new();
    let mut nomes: Vec<String> = Vec::new();
    for (indice, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let numero = indice + 1;
        let campos: Vec<&str> = linha.split('|').map(str::trim).collect();
        if campos.len() != 8 {
            return Err(format!(
                "linha {numero}: esperados 8 campos separados por |, vieram {}",
                campos.len()
            ));
        }
        let nome = campos[0].to_string();
        if nomes.contains(&nome) {
            return Err(format!("linha {numero}: relatório duplicado: {nome}"));
        }
        nomes.push(nome.clone());
        let frequencia = match campos[1] {
            "diaria" | "diária" => Frequencia::Diaria,
            "semanal" => Frequencia::Semanal(dia_semana_numero(campos[3]).ok_or_else(|| {
                format!("linha {numero}: dia da semana inválido: {:?}", campos[3])
            })?),
            "mensal" => {
                let dia: u32 = campos[3]
                    .parse()
                    .map_err(|_| format!("linha {numero}: dia do mês inválido: {:?}", campos[3]))?;
                if !(1..=28).contains(&dia) {
                    return Err(format!("linha {numero}: dia mensal deve ser 1..28"));
                }
                Frequencia::Mensal(dia)
            }
            outra => return Err(format!("linha {numero}: frequência inválida: {outra:?}")),
        };
        let (hora_txt, minuto_txt) = campos[2]
            .split_once(':')
            .ok_or_else(|| format!("linha {numero}: hora inválida: {:?}", campos[2]))?;
        let hora: u32 = hora_txt.parse().map_err(|_| format!("linha {numero}: hora inválida"))?;
        let minuto: u32 = minuto_txt
            .parse()
            .map_err(|_| format!("linha {numero}: minuto inválido"))?;
        if hora > 23 || minuto > 59 {
            return Err(format!("linha {numero}: hora fora do relógio: {:?}", campos[2]));
        }
        let canal = campos[4].to_string();
        if canal != "email" && canal != "chat" {
            return Err(format!("linha {numero}: canal deve ser email ou chat"));
        }
        let ativo = match campos[7] {
            "sim" => true,
            "nao" | "não" => false,
            outro => return Err(format!("linha {numero}: ativo deve ser sim ou nao: {outro:?}")),
        };
        relatorios.push(Relatorio {
            nome,
            frequencia,
            hora,
            minuto,
            canal,
            destino: campos[5].to_string(),
            fonte: campos[6].to_string(),
            ativo,
        });
    }
    if relatorios.is_empty() {
        return Err("nenhum relatório encontrado".to_string());
    }
    Ok(relatorios)
}

impl Relatorio {
    pub fn descrever_frequencia(&self) -> String {
        match &self.frequencia {
            Frequencia::Diaria => format!("diária às {:02}:{:02}", self.hora, self.minuto),
            Frequencia::Semanal(dia) => format!(
                "semanal ({}) às {:02}:{:02}",
                ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"]
                    [*dia as usize],
                self.hora,
                self.minuto
            ),
            Frequencia::Mensal(dia) => {
                format!("mensal (dia {dia}) às {:02}:{:02}", self.hora, self.minuto)
            }
        }
    }

    /// Próxima execução estritamente depois de `referencia`.
    pub fn proxima(&self, referencia: Momento) -> Momento {
        let hoje = referencia.com_hora(self.hora, self.minuto);
        match &self.frequencia {
            Frequencia::Diaria => {
                if hoje > referencia {
                    hoje
                } else {
                    hoje.somar_dias(1)
                }
            }
            Frequencia::Semanal(dia) => {
                let mut candidato = hoje;
                loop {
                    if candidato.dia_semana() == *dia && candidato > referencia {
                        return candidato;
                    }
                    candidato = candidato.somar_dias(1);
                }
            }
            Frequencia::Mensal(dia) => {
                let mut ano = referencia.ano;
                let mut mes = referencia.mes;
                loop {
                    let candidato = Momento {
                        ano,
                        mes,
                        dia: *dia,
                        hora: self.hora,
                        minuto: self.minuto,
                    };
                    if candidato > referencia {
                        return candidato;
                    }
                    mes += 1;
                    if mes > 12 {
                        mes = 1;
                        ano += 1;
                    }
                }
            }
        }
    }

    pub fn proximas(&self, referencia: Momento, quantidade: usize) -> Vec<Momento> {
        let mut lista = Vec::new();
        let mut cursor = referencia;
        for _ in 0..quantidade {
            let proxima = self.proxima(cursor);
            lista.push(proxima);
            cursor = proxima;
        }
        lista
    }
}

#[derive(Clone, Debug)]
pub struct ResumoMetrica {
    pub metrica: String,
    pub pontos: usize,
    pub soma: f64,
    pub media: f64,
    pub minimo: f64,
    pub maximo: f64,
    pub primeiro: f64,
    pub ultimo: f64,
    pub variacao_pct: f64,
    pub serie: Vec<(String, f64)>,
}

/// CSV `data,metrica,valor` agrupado por métrica, em ordem de data.
pub fn resumir_metricas(texto_csv: &str) -> Result<Vec<ResumoMetrica>, String> {
    let mut grupos: BTreeMap<String, Vec<(String, f64)>> = BTreeMap::new();
    for (indice, linha) in texto_csv.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || indice == 0 && linha.starts_with("data,") {
            continue;
        }
        let campos: Vec<&str> = linha.split(',').map(str::trim).collect();
        if campos.len() != 3 {
            return Err(format!("linha {}: esperadas 3 colunas data,metrica,valor", indice + 1));
        }
        Momento::analisar(campos[0])?;
        let valor: f64 = campos[2]
            .parse()
            .map_err(|_| format!("linha {}: valor inválido: {:?}", indice + 1, campos[2]))?;
        grupos
            .entry(campos[1].to_string())
            .or_default()
            .push((campos[0].to_string(), valor));
    }
    if grupos.is_empty() {
        return Err("nenhuma métrica encontrada".to_string());
    }
    let mut resumos = Vec::new();
    for (metrica, mut serie) in grupos {
        serie.sort_by(|a, b| a.0.cmp(&b.0));
        let valores: Vec<f64> = serie.iter().map(|(_, v)| *v).collect();
        let soma: f64 = valores.iter().sum();
        let primeiro = valores[0];
        let ultimo = valores[valores.len() - 1];
        resumos.push(ResumoMetrica {
            metrica,
            pontos: valores.len(),
            soma,
            media: soma / valores.len() as f64,
            minimo: valores.iter().cloned().fold(f64::INFINITY, f64::min),
            maximo: valores.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            primeiro,
            ultimo,
            variacao_pct: if primeiro != 0.0 {
                100.0 * (ultimo - primeiro) / primeiro
            } else {
                0.0
            },
            serie,
        });
    }
    Ok(resumos)
}

pub fn numero(valor: f64) -> String {
    if (valor - valor.round()).abs() < 0.005 {
        format!("{}", valor.round() as i64)
    } else {
        format!("{valor:.2}").replace('.', ",")
    }
}

/// Texto do boletim telegráfico (o que iria para e-mail/chat; aqui é local).
pub fn boletim(
    relatorios: &[Relatorio],
    resumos: &[ResumoMetrica],
    referencia: Momento,
) -> String {
    let mut texto = String::new();
    texto.push_str("=== BOLETIM TELEGRÁFICO · ARA 615 ===\n");
    texto.push_str(&format!(
        "expedido (simulação local) em {} ({})\n",
        referencia,
        referencia.nome_dia_semana()
    ));
    texto.push_str("--- métricas do período ---\n");
    for resumo in resumos {
        texto.push_str(&format!(
            "{}: soma {} · média {} · mín {} · máx {} · variação {:+.1}% ({} pontos)\n",
            resumo.metrica,
            numero(resumo.soma),
            numero(resumo.media),
            numero(resumo.minimo),
            numero(resumo.maximo),
            resumo.variacao_pct,
            resumo.pontos
        ));
    }
    texto.push_str("--- próximos envios programados ---\n");
    for (quando, relatorio) in agenda(relatorios, referencia) {
        texto.push_str(&format!(
            "{} {} → {} ({})\n",
            quando,
            relatorio.nome,
            mascara_destino(&relatorio.destino),
            relatorio.canal
        ));
    }
    texto.push_str("=== FIM DO BOLETIM · nenhum envio real foi feito ===\n");
    texto
}

/// Próxima execução de cada relatório ativo, ordenada.
pub fn agenda<'a>(relatorios: &'a [Relatorio], referencia: Momento) -> Vec<(Momento, &'a Relatorio)> {
    let mut itens: Vec<(Momento, &Relatorio)> = relatorios
        .iter()
        .filter(|r| r.ativo)
        .map(|r| (r.proxima(referencia), r))
        .collect();
    itens.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.nome.cmp(&b.1.nome)));
    itens
}

pub fn escapar_json(texto: &str) -> String {
    let mut saida = String::new();
    for c in texto.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

pub fn demo_json(relatorios: &[Relatorio], resumos: &[ResumoMetrica], referencia: Momento) -> String {
    let agenda_txt: Vec<String> = agenda(relatorios, referencia)
        .iter()
        .map(|(quando, r)| {
            format!(
                "{{\"nome\":\"{}\",\"quando\":\"{}\",\"dia_semana\":\"{}\",\"canal\":\"{}\",\"destino_mascarado\":\"{}\",\"frequencia\":\"{}\"}}",
                escapar_json(&r.nome),
                quando,
                quando.nome_dia_semana(),
                r.canal,
                escapar_json(&mascara_destino(&r.destino)),
                escapar_json(&r.descrever_frequencia())
            )
        })
        .collect();
    let metricas_txt: Vec<String> = resumos
        .iter()
        .map(|r| {
            format!(
                "{{\"metrica\":\"{}\",\"pontos\":{},\"soma\":{},\"media\":{:.2},\"minimo\":{},\"maximo\":{},\"variacao_pct\":{:.1}}}",
                escapar_json(&r.metrica),
                r.pontos,
                numero(r.soma).replace(',', "."),
                r.media,
                numero(r.minimo).replace(',', "."),
                numero(r.maximo).replace(',', "."),
                r.variacao_pct
            )
        })
        .collect();
    format!(
        "{{\"referencia\":\"{}\",\"ativos\":{},\"total\":{},\"agenda\":[{}],\"metricas\":[{}],\"boletim\":\"{}\"}}",
        referencia,
        relatorios.iter().filter(|r| r.ativo).count(),
        relatorios.len(),
        agenda_txt.join(","),
        metricas_txt.join(","),
        escapar_json(&boletim(relatorios, resumos, referencia))
    )
}
