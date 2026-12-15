//! grafico.svg gerado pelo próprio código: alcance por plataforma
//! (barras) com a taxa de engajamento anotada. Determinístico byte a byte.

use crate::exemplo::relatorio_demo;
use crate::nucleo::{fmt_int, fmt_pct, Relatorio};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg_de(r: &Relatorio) -> String {
    let cores = ["#ffb703", "#fb7185", "#38bdf8", "#a3e635", "#c084fc", "#f97316"];
    let max = r.por_plataforma.iter().map(|p| p.alcance).max().unwrap_or(1).max(1);
    let altura = 150 + r.por_plataforma.len() * 64;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"{}\" viewBox=\"0 0 820 {}\">\n",
        altura, altura));
    s.push_str("<rect width=\"820\" height=\"100%\" fill=\"#10142e\"/>\n");
    // Lâmpadas da marquise do outdoor.
    for i in 0..20 {
        let x = 30 + i * 40;
        let cor = if i % 2 == 0 { "#ffd60a" } else { "#ff8fa3" };
        s.push_str(&format!("<circle cx=\"{}\" cy=\"24\" r=\"7\" fill=\"{}\"/>\n", x, cor));
    }
    s.push_str("<text x=\"410\" y=\"72\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"30\" fill=\"#fff3d6\">PONTE SOCIAL · alcance por plataforma</text>\n");
    s.push_str(&format!(
        "<text x=\"410\" y=\"100\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"16\" fill=\"#c7cdf5\">alcance total {} · engajamento {} · taxa geral {}</text>\n",
        fmt_int(r.alcance_total), fmt_int(r.engajamento_total), fmt_pct(r.taxa_geral())));
    for (i, p) in r.por_plataforma.iter().enumerate() {
        let y = 130 + i * 64;
        let w = (p.alcance as f64 / max as f64 * 470.0).round() as u64;
        s.push_str(&format!(
            "<text x=\"30\" y=\"{}\" font-family=\"monospace\" font-size=\"17\" fill=\"#fff3d6\">{}</text>\n",
            y + 22, esc(&p.plataforma)));
        s.push_str(&format!(
            "<rect x=\"170\" y=\"{}\" width=\"{}\" height=\"30\" rx=\"4\" fill=\"{}\"/>\n",
            y, w.max(2), cores[i % cores.len()]));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#ffffff\">{} · taxa {}</text>\n",
            180 + w, y + 21, fmt_int(p.alcance), fmt_pct(p.taxa())));
    }
    s.push_str("</svg>\n");
    s
}

pub fn grafico_svg() -> String { grafico_svg_de(&relatorio_demo()) }

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn deterministico_e_com_valores() {
        assert_eq!(grafico_svg(), grafico_svg());
        let g = grafico_svg();
        assert!(g.contains("323.400") && g.contains("TikTok") && g.contains("199.000"));
    }
}
