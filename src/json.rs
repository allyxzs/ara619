//! JSON mínimo, só stdlib: escapar, montar respostas, ler campo string.

use crate::nucleo::Relatorio;

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn num2(v: f64) -> String { format!("{:.2}", if v == 0.0 { 0.0 } else { v }) }

pub fn relatorio_json(r: &Relatorio) -> String {
    let plats: Vec<String> = r.por_plataforma.iter().map(|p| format!(
        "{{\"plataforma\":\"{}\",\"posts\":{},\"alcance\":{},\"alcance_medio\":{},\"engajamento\":{},\"curtidas\":{},\"comentarios\":{},\"compartilhamentos\":{},\"taxa\":{},\"seguidores_inicial\":{},\"seguidores_atual\":{},\"crescimento\":{},\"crescimento_pct\":{}}}",
        escapar(&p.plataforma), p.posts, p.alcance, num2(p.alcance_medio()),
        p.engajamento, p.curtidas, p.comentarios, p.compartilhamentos,
        num2(p.taxa()), p.seguidores_inicial, p.seguidores_atual,
        p.crescimento(), num2(p.crescimento_pct()))).collect();
    let ranking: Vec<String> = r.ranking.iter().map(|&i| {
        let p = &r.posts[i];
        format!("{{\"plataforma\":\"{}\",\"data\":\"{}\",\"titulo\":\"{}\",\"alcance\":{},\"engajamento\":{},\"taxa\":{},\"seguidores\":{}}}",
            escapar(&p.plataforma), p.data, escapar(&p.titulo), p.alcance,
            p.engajamento(), num2(p.taxa()), p.seguidores)
    }).collect();
    let m = &r.posts[r.melhor];
    format!("{{\"posts\":{},\"plataformas\":{},\"alcance_total\":{},\"engajamento_total\":{},\"taxa_geral\":{},\"seguidores_iniciais\":{},\"seguidores_atuais\":{},\"crescimento_total\":{},\"por_plataforma\":[{}],\"melhor_post\":{{\"plataforma\":\"{}\",\"data\":\"{}\",\"titulo\":\"{}\",\"alcance\":{},\"engajamento\":{},\"taxa\":{}}},\"ranking\":[{}]}}",
        r.posts.len(), r.por_plataforma.len(), r.alcance_total, r.engajamento_total,
        num2(r.taxa_geral()), r.seguidores_iniciais, r.seguidores_atuais,
        r.crescimento_total(), plats.join(","),
        escapar(&m.plataforma), m.data, escapar(&m.titulo), m.alcance,
        m.engajamento(), num2(m.taxa()), ranking.join(","))
}

pub fn campo_string(corpo: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{}\"", chave);
    let inicio = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let mut chars = resto.chars();
    if chars.next()? != '"' { return None; }
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'), '\\' => out.push('\\'), '/' => out.push('/'),
                'n' => out.push('\n'), 'r' => out.push('\r'), 't' => out.push('\t'),
                'b' => out.push('\u{0008}'), 'f' => out.push('\u{000C}'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if hex.len() != 4 { return None; }
                    let mut code = u32::from_str_radix(&hex, 16).ok()?;
                    if (0xD800..0xDC00).contains(&code) {
                        let r2: String = chars.by_ref().take(6).collect();
                        if r2.len() == 6 && r2.starts_with("\\u") {
                            let baixo = u32::from_str_radix(&r2[2..], 16).ok()?;
                            code = 0x10000 + ((code - 0xD800) << 10) + (baixo - 0xDC00);
                        } else { return None; }
                    }
                    out.push(char::from_u32(code)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn le_csv_com_escapes() {
        let corpo = "{\"csv\":\"a,b\\ncaf\\u00e9 \\\"x\\\"\"}";
        assert_eq!(campo_string(corpo, "csv").unwrap(), "a,b\ncafé \"x\"");
        assert_eq!(campo_string(corpo, "outro"), None);
    }
}
