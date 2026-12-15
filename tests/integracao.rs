//! Integração: demo com valores conferidos, exemplo/ = embutido,
//! gráfico determinístico e rotas do servidor (health + domínio).

use ara619::exemplo::{relatorio_demo, CSV_DEMO};
use ara619::grafico::grafico_svg;
use ara619::nucleo::{fmt_int, fmt_pct, relatorio_texto};
use ara619::web::rotear;

#[test]
fn demo_valores_conferidos() {
    let r = relatorio_demo();
    assert_eq!(r.posts.len(), 12);
    assert_eq!(r.por_plataforma.len(), 3);
    assert_eq!(r.alcance_total, 323_400);
    assert_eq!(r.engajamento_total, 44_955);
    assert_eq!(fmt_pct(r.taxa_geral()), "13,90%");
    assert_eq!(r.seguidores_iniciais, 58_750);
    assert_eq!(r.seguidores_atuais, 74_010);
    assert_eq!(r.crescimento_total(), 15_260);
    let m = &r.posts[r.melhor];
    assert_eq!(m.titulo, "Praça à noite");
    assert_eq!(m.plataforma, "TikTok");
    assert_eq!(fmt_pct(m.taxa()), "17,79%");
    assert_eq!(r.por_plataforma[0].plataforma, "TikTok");
    assert_eq!(r.por_plataforma[0].alcance, 199_000);
    assert_eq!(r.por_plataforma[1].alcance, 77_100); // Instagram
    assert_eq!(r.por_plataforma[2].alcance, 47_300); // YouTube
    let texto = relatorio_texto(&r);
    assert!(texto.contains("323.400") && texto.contains("44.955"));
    assert_eq!(fmt_int(74_010), "74.010");
}

#[test]
fn exemplo_em_disco_igual_ao_embutido() {
    let disco = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/posts.csv")).unwrap();
    assert_eq!(disco, CSV_DEMO);
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().starts_with("<svg"));
}

#[test]
fn rotas_health_demo_analisar_404() {
    let (st, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(st, "200 OK");
    assert!(corpo.contains("\"ara619\"") && corpo.contains("6190"));
    let (st, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(st, "200 OK");
    assert!(corpo.contains("\"alcance_total\":323400"));
    assert!(corpo.contains("Praça à noite"));
    let csv = "plataforma,data,titulo,alcance,curtidas,comentarios,compartilhamentos,seguidores\\nInstagram,2026-12-10,Teste,1000,100,10,10,500";
    let (st, _, corpo) = rotear("POST", "/api/analisar", &format!("{{\"csv\":\"{}\"}}", csv));
    assert_eq!(st, "200 OK");
    assert!(corpo.contains("\"taxa_geral\":12.00"));
    let (st, _, _) = rotear("POST", "/api/analisar", "{\"csv\":\"lixo\"}");
    assert_eq!(st, "400 Bad Request");
    let (st, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(st, "200 OK");
    assert!(tipo.contains("text/html") && corpo.contains("PONTE SOCIAL"));
    assert_eq!(rotear("GET", "/nada", "").0, "404 Not Found");
}
