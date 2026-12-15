# ARA 619 · Ponte Social

![Demonstração do outdoor luminoso com contadores mecânicos](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 619: outdoor com contadores 619">

**Métricas e posts num só lugar — acenda o outdoor da praça e veja seus números rolarem.**

O Ponte Social é um agente local da família ARA (6xx Automação & Integrações)
que lê um CSV de posts das suas redes e devolve alcance, engajamento, taxa
por plataforma, melhor post, crescimento de seguidores e ranking — tudo na
sua máquina, sem conta, sem nuvem e sem mandar dado nenhum para fora.
Escrito em Rust usando **só a stdlib** (nenhuma crate externa).

> A demonstração usa dados de exemplo locais (simulação rotulada como tal).
> Nenhuma conexão com rede social é fingida: integração externa só acontece
> se você indicar explicitamente uma URL no comando `importar`.

## O que ele faz

- **Parser/validador CSV** de posts: cabeçalho obrigatório, campos entre
  aspas estilo RFC 4180 (`"Olá, praça"`), datas `AAAA-MM-DD` validadas no
  calendário (2026-02-30 é recusado), números inteiros ≥ 0 com separador
  de milhar opcional (`12.400`), erros com número da linha.
- **Taxa de engajamento** = (curtidas + comentários + compartilhamentos) ÷
  alcance, por post, por plataforma e geral (ponderada).
- **Totais e médias por plataforma**, **melhor post** (maior taxa),
  **crescimento de seguidores** (primeiro → último registro de cada conta)
  e **ranking** completo por taxa, com desempate por engajamento.
- **Interface-objeto**: um outdoor luminoso de praça à noite, com marquise
  de lâmpadas que alternam, contadores mecânicos de dígitos que rolam até
  os valores, cartazes por plataforma e o ranking da praça. Cole seu CSV
  na página e o outdoor reacende com os seus números.

## Demonstração (valores reais da demo)

```console
$ ./bin/ara619 demo
ARA 619 · Ponte Social — demonstração (simulação local, dados de exemplo)
Posts analisados: 12 em 3 plataforma(s)
Alcance total: 323.400 · Engajamento total: 44.955 · Taxa geral: 13,90%
Seguidores (soma das contas): 58.750 -> 74.010 (+15.260)

Por plataforma (alcance desc):
  TikTok     4 posts · alcance 199.000 (média 49.750) · engajamento 32.061 · taxa 16,11% · seguidores 32.100 -> 42.750 (+10.650 / 33,18%)
  Instagram  4 posts · alcance 77.100 (média 19.275) · engajamento 8.342 · taxa 10,82% · seguidores 18.200 -> 21.480 (+3.280 / 18,02%)
  YouTube    4 posts · alcance 47.300 (média 11.825) · engajamento 4.552 · taxa 9,62% · seguidores 8.450 -> 9.780 (+1.330 / 15,74%)

Melhor post (maior taxa): "Praça à noite" (TikTok, 2026-12-11) — taxa 17,79%, engajamento 10.923, alcance 61.400
```

O ranking completo (12 posts) vai de "Praça à noite" (17,79%) até
"Guia completo da oficina" (7,99%). Os dados são os de
[`exemplo/posts.csv`](exemplo/posts.csv): 4 posts de Instagram, 4 de TikTok
e 4 de YouTube entre 2026-11-03 e 2026-12-12.

![Print do outdoor](assets/print.png)

![Gráfico de alcance por plataforma, gerado pelo próprio código](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust/cargo instalados. Nenhuma dependência é baixada.

```bash
./bin/ara619 demo                          # demonstração fixa, offline
./bin/ara619 analisar exemplo/posts.csv    # relatório completo do seu CSV
./bin/ara619 ranking exemplo/posts.csv --top 3
./bin/ara619 grafico assets/grafico.svg    # SVG determinístico (byte a byte)
./bin/ara619 serve                         # outdoor em http://127.0.0.1:6190/
./bin/ara619 --help
./bin/ara619 --version                     # ara619 1.0.0
```

Ou via Makefile: `make build`, `make test`, `make demo`, `make grafico`,
`make serve`, `make assets`, `make check`, `make clean`.

## Formato do CSV

```csv
plataforma,data,titulo,alcance,curtidas,comentarios,compartilhamentos,seguidores
Instagram,2026-12-10,Tour pela praça iluminada,27600,2890,264,231,21480
TikTok,2026-12-11,Praça à noite,61400,9020,533,1370,42750
```

- `seguidores` é o total da conta **na data do post** (é daí que sai o
  crescimento: primeiro registro → último registro de cada plataforma).
- O cabeçalho aceita acentos (`título`, `comentários`); a ordem é fixa.
- Títulos com vírgula vão entre aspas: `"Olá, praça"`.

## Integração externa (opcional, explícita)

```bash
ARA619_TOKEN=... ./bin/ara619 importar --url http://meu-servidor/posts.csv --token-env ARA619_TOKEN
```

- Só baixa da URL que **você** indicar; demo, testes e CI nunca acessam a rede.
- A stdlib do Rust não tem TLS, então só `http://` é aceito — `https://`
  é recusado com explicação, nunca fingido. Para fontes https, baixe o CSV
  você mesmo e use `analisar`.
- O token vem da variável de ambiente indicada, vai no cabeçalho
  `Authorization: Bearer` e é sempre exibido mascarado (`••••1234`) —
  nunca gravado em arquivo, exemplo ou log.

## Interface web e API JSON

`./bin/ara619 serve` sobe o outdoor em **http://127.0.0.1:6190/** (só
localhost). A página mostra os contadores rolando, os cartazes por
plataforma, o ranking e um campo para colar seu CSV e reanalisar na hora.

| Rota | O que devolve |
| --- | --- |
| `GET /` | a página do outdoor |
| `GET /api/health` | `{"ok":true,"agente":"ara619","nome":"Ponte Social","porta":6190}` |
| `GET /api/demo` | relatório JSON da demonstração |
| `POST /api/analisar` | corpo `{"csv":"plataforma,data,..."}` → relatório JSON (400 com `{"erro":...}` se o CSV for inválido) |

O relatório JSON traz `alcance_total`, `engajamento_total`, `taxa_geral`,
`seguidores_iniciais/atuais`, `crescimento_total`, `por_plataforma[]`
(com taxa, médias e crescimento), `melhor_post` e `ranking[]`.

## Testes

```bash
cargo test   # 11 testes: 7 unitários + 4 de integração
```

Cobrem parser (aspas, milhar, cabeçalho/data/número inválidos), taxa,
totais, melhor post, crescimento, máscara de segredo, valores conferidos
da demo (323.400 / 44.955 / 13,90% / 74.010), gráfico determinístico e as
rotas do servidor (`/api/health`, `/api/demo`, `/api/analisar`, 404).
O CI (`.github/workflows/ci.yml`, ubuntu-24.04) roda testes, demo,
análise, ranking e confere `assets/grafico.svg` byte a byte.

## Privacidade

Local e privado por desenho: sem nuvem, sem CDN, sem fonte externa, sem
telemetria. O servidor escuta só em `127.0.0.1:6190`. Seus CSVs ficam na
sua máquina; a única saída de rede possível é o `importar` para a URL que
você mesmo indicar.

## Estrutura

```
src/nucleo.rs    parser CSV, engajamento, plataformas, ranking, máscara
src/exemplo.rs   CSV de demonstração embutido (= exemplo/posts.csv)
src/grafico.rs   grafico.svg gerado pelo próprio código
src/json.rs      JSON mínimo (só stdlib)
src/web.rs       servidor local + página do outdoor
src/main.rs      CLI (demo/analisar/ranking/importar/grafico/serve)
tests/integracao.rs
exemplo/posts.csv
tools/make_assets.py   gera print.png e demo.gif (820x460, PIL)
assets/          logo.svg, print.png, demo.gif, grafico.svg
bin/ara619       lançador executável
```

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
