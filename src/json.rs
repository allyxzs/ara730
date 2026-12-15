//! JSON montado à mão (só stdlib): escape e serialização do resultado.

use crate::nucleo::{Plano, Resultado};

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn num(v: f64) -> String {
    // 4 casas, sem zeros à toa à direita além do necessário.
    let s = format!("{:.4}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

fn lista_textos(itens: &[String]) -> String {
    let partes: Vec<String> = itens.iter().map(|t| format!("\"{}\"", escapar(t))).collect();
    format!("[{}]", partes.join(","))
}

pub fn resultado_json(p: &Plano, r: &Resultado) -> String {
    let falhas: Vec<String> = p
        .falhas
        .iter()
        .map(|f| {
            format!(
                "{{\"tipo\":\"{}\",\"probabilidade\":{},\"duracao_min\":{},\"inicio_min\":{},\"raio_pct\":{},\"intensidade\":{}}}",
                escapar(&f.tipo),
                num(f.probabilidade),
                f.duracao_min,
                f.inicio_min,
                num(f.raio_pct),
                num(f.intensidade)
            )
        })
        .collect();
    let serie: Vec<String> = r
        .minutos
        .iter()
        .map(|m| {
            format!(
                "{{\"minuto\":{},\"latencia_ms\":{},\"p95_ms\":{},\"erro_pct\":{},\"erros\":{},\"falhas_ativas\":{}}}",
                m.minuto,
                num(m.latencia_ms),
                num(m.p95_ms),
                num(m.erro_pct),
                num(m.erros),
                m.falhas_ativas
            )
        })
        .collect();
    format!(
        "{{\"alvo\":\"{}\",\"hipotese\":\"{}\",\"slo_pct\":{},\"janela_min\":{},\"seed\":{},\"rollback\":\"{}\",\"falhas\":[{}],\"total_requisicoes\":{},\"total_erros\":{},\"disponibilidade_pct\":{},\"latencia_media_ms\":{},\"p95_ms\":{},\"erro_pct\":{},\"orcamento_erros\":{},\"queima_pct\":{},\"taxa_queima\":{},\"bloqueado\":{},\"bloqueios\":{},\"alertas\":{},\"veredito\":\"{}\",\"serie\":[{}]}}",
        escapar(&p.alvo),
        escapar(&p.hipotese),
        num(p.slo_pct),
        p.janela_min,
        p.seed,
        escapar(&p.rollback),
        falhas.join(","),
        r.total_requisicoes,
        num(r.total_erros),
        num(r.disponibilidade_pct),
        num(r.latencia_media_ms),
        num(r.p95_ms),
        num(r.erro_pct),
        num(r.orcamento_erros),
        num(r.queima_pct),
        num(r.taxa_queima),
        r.bloqueado(),
        lista_textos(&r.bloqueios),
        lista_textos(&r.alertas),
        r.veredito,
        serie.join(",")
    )
}

/// Extrai um campo string de um JSON simples `{"plano":"..."}` (com escapes).
pub fn campo_string(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let pos = corpo.find(&chave)? + chave.len();
    let resto = corpo[pos..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = resto.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let cod = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(cod).unwrap_or('?'));
                }
                outro => out.push(outro),
            },
            c => out.push(c),
        }
    }
    None
}
