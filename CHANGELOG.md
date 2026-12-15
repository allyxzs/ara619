# Changelog

## 1.0.0 — 2026-12-15

- Lançamento do ARA 619 · Ponte Social (família 6xx Automação & Integrações).
- Parser/validador CSV de posts (plataforma, data, título, alcance,
  curtidas, comentários, compartilhamentos, seguidores), com aspas RFC 4180,
  datas validadas no calendário e números com separador de milhar.
- Taxa de engajamento por post/plataforma/geral, totais e médias por
  plataforma, melhor post, crescimento de seguidores e ranking.
- CLI: `demo`, `analisar`, `ranking [--top N]`, `importar --url http://...`
  (só URL explícita do usuário; sem TLS na stdlib, token via env mascarado),
  `grafico`, `serve`, `--help`, `--version`.
- Interface-objeto: outdoor luminoso de praça à noite com marquise de
  lâmpadas e contadores mecânicos de dígitos, em http://127.0.0.1:6190/.
- Só stdlib Rust, sem crates externas; demo/testes 100% offline.
