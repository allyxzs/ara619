//! Dados de exemplo embutidos (idênticos a exemplo/posts.csv).
//! Simulação local rotulada: nenhum dado real de rede social.

use crate::nucleo::{analisar, parse_csv, Relatorio};

pub const CSV_DEMO: &str = include_str!("../exemplo/posts.csv");

pub fn relatorio_demo() -> Relatorio {
    analisar(parse_csv(CSV_DEMO).expect("CSV de exemplo válido"))
}
