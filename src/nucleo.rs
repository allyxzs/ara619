//! Núcleo: CSV de posts sociais, engajamento, plataformas, ranking.
//!
//! Formato (cabeçalho obrigatório, nesta ordem; aceita acentos):
//! plataforma,data,titulo,alcance,curtidas,comentarios,compartilhamentos,seguidores
//! - data: AAAA-MM-DD válida no calendário
//! - números: inteiros >= 0 (aceita separador de milhar com ponto: 12.400)
//! - campos podem vir entre aspas ("a,b" e "" escapado), estilo RFC 4180
//! `seguidores` é o total da conta na data do post (para crescimento).

#[derive(Debug, Clone, PartialEq)]
pub struct Post {
    pub plataforma: String,
    pub data: String,
    pub titulo: String,
    pub alcance: u64,
    pub curtidas: u64,
    pub comentarios: u64,
    pub compartilhamentos: u64,
    pub seguidores: u64,
}

impl Post {
    pub fn engajamento(&self) -> u64 {
        self.curtidas + self.comentarios + self.compartilhamentos
    }
    /// Taxa de engajamento sobre o alcance, em % (0 se alcance 0).
    pub fn taxa(&self) -> f64 {
        if self.alcance == 0 {
            0.0
        } else {
            self.engajamento() as f64 * 100.0 / self.alcance as f64
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlatStats {
    pub plataforma: String,
    pub posts: usize,
    pub alcance: u64,
    pub engajamento: u64,
    pub curtidas: u64,
    pub comentarios: u64,
    pub compartilhamentos: u64,
    pub seguidores_inicial: u64,
    pub seguidores_atual: u64,
}

impl PlatStats {
    pub fn taxa(&self) -> f64 {
        if self.alcance == 0 { 0.0 } else { self.engajamento as f64 * 100.0 / self.alcance as f64 }
    }
    pub fn alcance_medio(&self) -> f64 {
        self.alcance as f64 / self.posts.max(1) as f64
    }
    pub fn crescimento(&self) -> i64 {
        self.seguidores_atual as i64 - self.seguidores_inicial as i64
    }
    pub fn crescimento_pct(&self) -> f64 {
        if self.seguidores_inicial == 0 { 0.0 }
        else { self.crescimento() as f64 * 100.0 / self.seguidores_inicial as f64 }
    }
}

#[derive(Debug, Clone)]
pub struct Relatorio {
    pub posts: Vec<Post>,
    pub alcance_total: u64,
    pub engajamento_total: u64,
    pub seguidores_atuais: u64,
    pub seguidores_iniciais: u64,
    pub por_plataforma: Vec<PlatStats>, // ordenado por alcance desc
    pub melhor: usize,                  // índice em posts (maior taxa)
    pub ranking: Vec<usize>,            // índices por taxa desc, desempate engajamento
}

impl Relatorio {
    pub fn taxa_geral(&self) -> f64 {
        if self.alcance_total == 0 { 0.0 }
        else { self.engajamento_total as f64 * 100.0 / self.alcance_total as f64 }
    }
    pub fn crescimento_total(&self) -> i64 {
        self.seguidores_atuais as i64 - self.seguidores_iniciais as i64
    }
}

fn sem_acento(s: &str) -> String {
    s.trim().to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'â' | 'ã' => 'a', 'é' | 'ê' => 'e', 'í' => 'i',
        'ó' | 'ô' | 'õ' => 'o', 'ú' => 'u', 'ç' => 'c', _ => c,
    }).collect()
}

/// Divide uma linha CSV respeitando aspas. Erro se aspas não fecharem.
pub fn dividir_csv(linha: &str) -> Result<Vec<String>, String> {
    let mut campos = Vec::new();
    let mut atual = String::new();
    let mut chars = linha.chars().peekable();
    let mut em_aspas = false;
    let mut comecou = false;
    while let Some(c) = chars.next() {
        if em_aspas {
            if c == '"' {
                if chars.peek() == Some(&'"') { chars.next(); atual.push('"'); }
                else { em_aspas = false; }
            } else { atual.push(c); }
        } else if c == '"' && atual.trim().is_empty() && !comecou {
            em_aspas = true; comecou = true; atual.clear();
        } else if c == ',' {
            campos.push(atual.trim().to_string()); atual = String::new(); comecou = false;
        } else { atual.push(c); comecou = true; }
    }
    if em_aspas { return Err("aspas não fechadas".to_string()); }
    campos.push(atual.trim().to_string());
    Ok(campos)
}

pub fn data_valida(d: &str) -> bool {
    let p: Vec<&str> = d.split('-').collect();
    if p.len() != 3 || p[0].len() != 4 || p[1].len() != 2 || p[2].len() != 2 { return false; }
    let (Ok(ano), Ok(mes), Ok(dia)) = (p[0].parse::<i64>(), p[1].parse::<u32>(), p[2].parse::<u32>())
        else { return false };
    if !(1..=12).contains(&mes) || dia == 0 { return false; }
    let bissexto = (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0;
    let max = match mes { 2 => if bissexto { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 };
    dia <= max
}

fn numero(s: &str, campo: &str, linha: usize) -> Result<u64, String> {
    let limpo: String = s.trim().replace('.', "").replace(' ', "");
    limpo.parse::<u64>()
        .map_err(|_| format!("linha {}: {} inválido: {:?}", linha, campo, s))
}

pub fn parse_csv(texto: &str) -> Result<Vec<Post>, String> {
    let mut linhas = texto.lines().enumerate()
        .filter(|(_, l)| !l.trim().is_empty());
    let (_, cab) = linhas.next().ok_or("CSV vazio: falta o cabeçalho")?;
    let esperado = ["plataforma","data","titulo","alcance","curtidas","comentarios","compartilhamentos","seguidores"];
    let obtido: Vec<String> = dividir_csv(cab)?.iter().map(|c| sem_acento(c)).collect();
    if obtido != esperado {
        return Err(format!("cabeçalho inesperado: {:?} (esperado: {})",
            obtido.join(","), esperado.join(",")));
    }
    let mut posts = Vec::new();
    for (i, linha) in linhas {
        let n = i + 1;
        let c = dividir_csv(linha).map_err(|e| format!("linha {}: {}", n, e))?;
        if c.len() != 8 {
            return Err(format!("linha {}: {} campos, esperados 8", n, c.len()));
        }
        if c[0].is_empty() { return Err(format!("linha {}: plataforma vazia", n)); }
        if !data_valida(&c[1]) {
            return Err(format!("linha {}: data inválida {:?} (use AAAA-MM-DD)", n, c[1]));
        }
        if c[2].is_empty() { return Err(format!("linha {}: titulo vazio", n)); }
        posts.push(Post {
            plataforma: c[0].clone(), data: c[1].clone(), titulo: c[2].clone(),
            alcance: numero(&c[3], "alcance", n)?,
            curtidas: numero(&c[4], "curtidas", n)?,
            comentarios: numero(&c[5], "comentarios", n)?,
            compartilhamentos: numero(&c[6], "compartilhamentos", n)?,
            seguidores: numero(&c[7], "seguidores", n)?,
        });
    }
    if posts.is_empty() { return Err("CSV sem nenhum post".to_string()); }
    Ok(posts)
}

pub fn analisar(posts: Vec<Post>) -> Relatorio {
    let alcance_total: u64 = posts.iter().map(|p| p.alcance).sum();
    let engajamento_total: u64 = posts.iter().map(|p| p.engajamento()).sum();
    // Plataformas na ordem de primeira aparição, depois ordena por alcance.
    let mut nomes: Vec<String> = Vec::new();
    for p in &posts { if !nomes.contains(&p.plataforma) { nomes.push(p.plataforma.clone()); } }
    let mut por_plataforma: Vec<PlatStats> = nomes.iter().map(|nome| {
        let mut do_plat: Vec<&Post> = posts.iter().filter(|p| &p.plataforma == nome).collect();
        do_plat.sort_by(|a, b| a.data.cmp(&b.data));
        PlatStats {
            plataforma: nome.clone(), posts: do_plat.len(),
            alcance: do_plat.iter().map(|p| p.alcance).sum(),
            engajamento: do_plat.iter().map(|p| p.engajamento()).sum(),
            curtidas: do_plat.iter().map(|p| p.curtidas).sum(),
            comentarios: do_plat.iter().map(|p| p.comentarios).sum(),
            compartilhamentos: do_plat.iter().map(|p| p.compartilhamentos).sum(),
            seguidores_inicial: do_plat.first().map(|p| p.seguidores).unwrap_or(0),
            seguidores_atual: do_plat.last().map(|p| p.seguidores).unwrap_or(0),
        }
    }).collect();
    por_plataforma.sort_by(|a, b| b.alcance.cmp(&a.alcance).then(a.plataforma.cmp(&b.plataforma)));
    let seguidores_atuais: u64 = por_plataforma.iter().map(|s| s.seguidores_atual).sum();
    let seguidores_iniciais: u64 = por_plataforma.iter().map(|s| s.seguidores_inicial).sum();
    let mut ranking: Vec<usize> = (0..posts.len()).collect();
    ranking.sort_by(|&a, &b| posts[b].taxa().partial_cmp(&posts[a].taxa()).unwrap()
        .then(posts[b].engajamento().cmp(&posts[a].engajamento()))
        .then(posts[a].data.cmp(&posts[b].data)));
    let melhor = ranking[0];
    Relatorio { posts, alcance_total, engajamento_total, seguidores_atuais,
        seguidores_iniciais, por_plataforma, melhor, ranking }
}

/// Mascara segredo para saída/UI/logs: só os 4 últimos caracteres.
pub fn mascarar(segredo: &str) -> String {
    let chars: Vec<char> = segredo.chars().collect();
    if chars.len() <= 4 { "••••".to_string() }
    else { format!("••••{}", chars[chars.len()-4..].iter().collect::<String>()) }
}

/// Inteiro com separador de milhar pt-BR: 323400 -> "323.400".
pub fn fmt_int(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push('.'); }
        out.push(c);
    }
    out
}

pub fn fmt_sinal(n: i64) -> String {
    if n >= 0 { format!("+{}", fmt_int(n as u64)) } else { format!("-{}", fmt_int((-n) as u64)) }
}

/// Percentual pt-BR com 2 casas: 13.901 -> "13,90%".
pub fn fmt_pct(v: f64) -> String { format!("{:.2}%", v).replace('.', ",") }

pub fn relatorio_texto(r: &Relatorio) -> String {
    let mut s = String::new();
    s.push_str(&format!("Posts analisados: {} em {} plataforma(s)\n",
        r.posts.len(), r.por_plataforma.len()));
    s.push_str(&format!("Alcance total: {} · Engajamento total: {} · Taxa geral: {}\n",
        fmt_int(r.alcance_total), fmt_int(r.engajamento_total), fmt_pct(r.taxa_geral())));
    s.push_str(&format!("Seguidores (soma das contas): {} -> {} ({})\n",
        fmt_int(r.seguidores_iniciais), fmt_int(r.seguidores_atuais),
        fmt_sinal(r.crescimento_total())));
    s.push_str("\nPor plataforma (alcance desc):\n");
    for p in &r.por_plataforma {
        s.push_str(&format!(
            "  {:<10} {} posts · alcance {} (média {}) · engajamento {} · taxa {} · seguidores {} -> {} ({} / {})\n",
            p.plataforma, p.posts, fmt_int(p.alcance), fmt_int(p.alcance_medio().round() as u64),
            fmt_int(p.engajamento), fmt_pct(p.taxa()),
            fmt_int(p.seguidores_inicial), fmt_int(p.seguidores_atual),
            fmt_sinal(p.crescimento()), fmt_pct(p.crescimento_pct())));
    }
    let m = &r.posts[r.melhor];
    s.push_str(&format!("\nMelhor post (maior taxa): \"{}\" ({}, {}) — taxa {}, engajamento {}, alcance {}\n",
        m.titulo, m.plataforma, m.data, fmt_pct(m.taxa()),
        fmt_int(m.engajamento()), fmt_int(m.alcance)));
    s.push_str("\nRanking por taxa de engajamento:\n");
    for (pos, &i) in r.ranking.iter().enumerate() {
        let p = &r.posts[i];
        s.push_str(&format!("  {:>2}. {:<10} {} {:<28} taxa {:>7} · eng. {:>7} · alcance {:>7}\n",
            pos + 1, p.plataforma, p.data, p.titulo, fmt_pct(p.taxa()),
            fmt_int(p.engajamento()), fmt_int(p.alcance)));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    const MINI: &str = "plataforma,data,titulo,alcance,curtidas,comentarios,compartilhamentos,seguidores\n\
        Instagram,2026-12-01,\"Olá, praça\",1000,100,10,10,500\n\
        Instagram,2026-12-10,Segundo,2000,100,0,0,650\n\
        TikTok,2026-12-05,Viral,500,100,50,50,300\n";

    #[test]
    fn parse_com_aspas_e_taxa() {
        let posts = parse_csv(MINI).unwrap();
        assert_eq!(posts.len(), 3);
        assert_eq!(posts[0].titulo, "Olá, praça");
        assert_eq!(posts[0].engajamento(), 120);
        assert!((posts[0].taxa() - 12.0).abs() < 1e-9);
    }
    #[test]
    fn analise_totais_melhor_crescimento() {
        let r = analisar(parse_csv(MINI).unwrap());
        assert_eq!(r.alcance_total, 3500);
        assert_eq!(r.engajamento_total, 420);
        assert_eq!(r.posts[r.melhor].titulo, "Viral"); // 40%
        assert_eq!(r.seguidores_atuais, 950);
        assert_eq!(r.crescimento_total(), 150);
        assert_eq!(r.por_plataforma[0].plataforma, "Instagram");
        assert_eq!(r.por_plataforma[0].crescimento(), 150);
        assert_eq!(r.ranking[0], r.melhor);
    }
    #[test]
    fn rejeita_cabecalho_data_e_numero() {
        assert!(parse_csv("a,b,c\n1,2,3").is_err());
        assert!(parse_csv(&MINI.replace("2026-12-01", "2026-02-30")).is_err());
        assert!(parse_csv(&MINI.replace(",1000,", ",mil,")).is_err());
        assert!(parse_csv(&MINI.replace(",1000,", ",-5,")).is_err());
        assert!(data_valida("2024-02-29") && !data_valida("2026-02-29"));
    }
    #[test]
    fn mascara_e_formatos() {
        assert_eq!(mascarar("token-secreto-1234"), "••••1234");
        assert_eq!(mascarar("abc"), "••••");
        assert_eq!(fmt_int(323400), "323.400");
        assert_eq!(fmt_pct(13.901), "13,90%");
        assert_eq!(fmt_sinal(-1234), "-1.234");
    }
    #[test]
    fn milhar_com_ponto_aceito() {
        let posts = parse_csv(&MINI.replace(",1000,", ",1.000,")).unwrap();
        assert_eq!(posts[0].alcance, 1000);
    }
}
