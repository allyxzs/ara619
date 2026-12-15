//! CLI do ARA 619 · Ponte Social: demo, analisar, ranking, importar,
//! grafico, serve, --help, --version.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::ExitCode;
use std::time::Duration;

use ara619::exemplo::relatorio_demo;
use ara619::grafico::grafico_svg;
use ara619::nucleo::{analisar, fmt_int, fmt_pct, mascarar, parse_csv, relatorio_texto};
use ara619::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 619 · Ponte Social — métricas e posts num só lugar
Outdoor luminoso local: alcance, engajamento, ranking e crescimento
de seguidores a partir de um CSV de posts. Nada sai da sua máquina.

Uso:
  ara619 demo                      demonstração fixa (simulação local, exemplo/posts.csv)
  ara619 analisar arquivo.csv      relatório completo do seu CSV
  ara619 ranking arquivo.csv [--top N]   só o ranking por taxa (padrão: todos)
  ara619 importar --url http://host/posts.csv [--token-env VAR]
                                   baixa um CSV da URL que VOCÊ indicar e analisa
  ara619 grafico [caminho]         gera o SVG (padrão: assets/grafico.svg)
  ara619 serve [porta]             outdoor em http://127.0.0.1:6190/
  ara619 --help | --version

CSV esperado (cabeçalho obrigatório):
  plataforma,data,titulo,alcance,curtidas,comentarios,compartilhamentos,seguidores
  Instagram,2026-12-10,Tour pela praça,27600,2890,264,231,21480

Integração externa: só com --url explícito seu. A stdlib do Rust não tem
TLS, então só http:// é aceito (https é recusado, nunca fingido). O token,
se houver, vem da variável de ambiente indicada em --token-env, vai no
cabeçalho Authorization e é sempre exibido mascarado (••••1234).
Demo, testes e CI são 100% offline e determinísticos.";

fn ler_csv(caminho: &str) -> Result<ara619::nucleo::Relatorio, String> {
    let texto = std::fs::read_to_string(caminho)
        .map_err(|e| format!("não consegui ler {}: {}", caminho, e))?;
    Ok(analisar(parse_csv(&texto)?))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            println!("ARA 619 · Ponte Social — demonstração (simulação local, dados de exemplo)");
            print!("{}", relatorio_texto(&relatorio_demo()));
            ExitCode::SUCCESS
        }
        "analisar" => match args.get(1) {
            None => { eprintln!("uso: ara619 analisar arquivo.csv"); ExitCode::from(2) }
            Some(c) => match ler_csv(c) {
                Ok(r) => { println!("ARA 619 · Ponte Social — {}", c);
                    print!("{}", relatorio_texto(&r)); ExitCode::SUCCESS }
                Err(e) => { eprintln!("análise recusada: {}", e); ExitCode::from(2) }
            },
        },
        "ranking" => ranking_cli(&args[1..]),
        "importar" => importar_cli(&args[1..]),
        "grafico" => {
            let caminho = args.get(1).cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => { println!("gráfico gravado em {}", caminho); ExitCode::SUCCESS }
                Err(e) => { eprintln!("não consegui gravar {}: {}", caminho, e); ExitCode::from(2) }
            }
        }
        "serve" => {
            let porta = match args.get(1) {
                None => PORTA_PADRAO,
                Some(p) => match p.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => { eprintln!("porta inválida: {} (padrão {})", p, PORTA_PADRAO);
                        return ExitCode::from(2); }
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => { eprintln!("não consegui acender o outdoor em 127.0.0.1:{}: {}", porta, e);
                    ExitCode::from(2) }
            }
        }
        "--help" | "-h" | "help" => { println!("{}", AJUDA); ExitCode::SUCCESS }
        "--version" | "-V" => { println!("ara619 1.0.0"); ExitCode::SUCCESS }
        outro => { eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA); ExitCode::from(2) }
    }
}

fn ranking_cli(args: &[String]) -> ExitCode {
    let Some(caminho) = args.first() else {
        eprintln!("uso: ara619 ranking arquivo.csv [--top N]"); return ExitCode::from(2);
    };
    let mut top: Option<usize> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--top" {
            top = args.get(i + 1).and_then(|v| v.parse().ok());
            if top.is_none() { eprintln!("--top pede um número, ex.: --top 5"); return ExitCode::from(2); }
            i += 2;
        } else { eprintln!("opção desconhecida: {}", args[i]); return ExitCode::from(2); }
    }
    match ler_csv(caminho) {
        Ok(r) => {
            let n = top.unwrap_or(r.ranking.len()).min(r.ranking.len());
            println!("Ranking por taxa de engajamento (top {} de {}):", n, r.ranking.len());
            for (pos, &idx) in r.ranking.iter().take(n).enumerate() {
                let p = &r.posts[idx];
                println!("  {:>2}. {:<10} {} {:<28} taxa {:>7} · eng. {:>7} · alcance {:>7}",
                    pos + 1, p.plataforma, p.data, p.titulo, fmt_pct(p.taxa()),
                    fmt_int(p.engajamento()), fmt_int(p.alcance));
            }
            ExitCode::SUCCESS
        }
        Err(e) => { eprintln!("ranking recusado: {}", e); ExitCode::from(2) }
    }
}

/// Importação externa real, só da URL http:// indicada pelo usuário.
/// Sem TLS na stdlib: https é recusado com explicação, nunca fingido.
fn importar_cli(args: &[String]) -> ExitCode {
    let mut url: Option<String> = None;
    let mut token_env: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--url" => { url = args.get(i + 1).cloned(); i += 2; }
            "--token-env" => { token_env = args.get(i + 1).cloned(); i += 2; }
            outro => { eprintln!("opção desconhecida: {}", outro); return ExitCode::from(2); }
        }
    }
    let Some(url) = url else {
        eprintln!("uso: ara619 importar --url http://host/posts.csv [--token-env VAR]");
        return ExitCode::from(2);
    };
    if url.starts_with("https://") {
        eprintln!("https não suportado: a stdlib do Rust não tem TLS. \
                   Baixe o CSV você mesmo e use: ara619 analisar arquivo.csv");
        return ExitCode::from(2);
    }
    let token = match &token_env {
        Some(var) => match std::env::var(var) {
            Ok(t) if !t.is_empty() => Some(t),
            _ => { eprintln!("variável {} vazia ou inexistente", var); return ExitCode::from(2); }
        },
        None => None,
    };
    if let Some(t) = &token {
        println!("token de {}: {} (mascarado)", token_env.as_deref().unwrap(), mascarar(t));
    }
    match baixar_http(&url, token.as_deref()) {
        Ok(csv) => match parse_csv(&csv) {
            Ok(posts) => { println!("ARA 619 · Ponte Social — importado de {}", url);
                print!("{}", relatorio_texto(&analisar(posts))); ExitCode::SUCCESS }
            Err(e) => { eprintln!("CSV importado recusado: {}", e); ExitCode::from(2) }
        },
        Err(e) => { eprintln!("importação falhou: {}", e); ExitCode::from(2) }
    }
}

fn baixar_http(url: &str, token: Option<&str>) -> Result<String, String> {
    let resto = url.strip_prefix("http://")
        .ok_or("só URLs http:// são aceitas (stdlib sem TLS)")?;
    let (hostporta, caminho) = match resto.find('/') {
        Some(p) => (&resto[..p], &resto[p..]),
        None => (resto, "/"),
    };
    let destino = if hostporta.contains(':') { hostporta.to_string() }
        else { format!("{}:80", hostporta) };
    let mut fluxo = TcpStream::connect(&destino)
        .map_err(|e| format!("não conectou em {}: {}", destino, e))?;
    fluxo.set_read_timeout(Some(Duration::from_secs(15))).ok();
    let mut pedido = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nAccept: text/csv\r\nConnection: close\r\n",
        caminho, hostporta);
    if let Some(t) = token { pedido.push_str(&format!("Authorization: Bearer {}\r\n", t)); }
    pedido.push_str("\r\n");
    fluxo.write_all(pedido.as_bytes()).map_err(|e| e.to_string())?;
    let mut resp = String::new();
    fluxo.read_to_string(&mut resp).map_err(|e| e.to_string())?;
    let (cab, corpo) = resp.split_once("\r\n\r\n").ok_or("resposta HTTP inválida")?;
    let status = cab.lines().next().unwrap_or("");
    if !status.contains(" 200") { return Err(format!("servidor respondeu: {}", status)); }
    Ok(corpo.to_string())
}
