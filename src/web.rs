//! Servidor local (só 127.0.0.1) e a página-objeto: outdoor luminoso
//! de praça à noite, marquise de lâmpadas e contadores mecânicos de
//! dígitos que rolam. Sem CDN, sem fonte externa: 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::relatorio_demo;
use crate::json::{campo_string, escapar, relatorio_json};
use crate::nucleo::{analisar, parse_csv};

pub const PORTA_PADRAO: u16 = 6190;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 619 · Ponte Social — outdoor em http://127.0.0.1:{}/ (Ctrl+C para apagar)", porta);
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo { let _ = atender(&mut s); }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cab: Option<usize> = None;
    let mut corpo_len = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 { break; }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 { break; }
        if fim_cab.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cab = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        corpo_len = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cab { if dados.len() >= fim + corpo_len { break; } }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, tipo, texto.len(), texto);
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (status, JSON, format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

/// Roteamento puro, testável sem socket.
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => ("200 OK", JSON,
            "{\"ok\":true,\"agente\":\"ara619\",\"nome\":\"Ponte Social\",\"porta\":6190}".to_string()),
        ("GET", "/api/demo") => ("200 OK", JSON, relatorio_json(&relatorio_demo())),
        ("POST", "/api/analisar") => {
            match campo_string(corpo, "csv") {
                None => erro("400 Bad Request", "envie JSON {\"csv\":\"plataforma,data,...\"}"),
                Some(csv) => match parse_csv(&csv) {
                    Ok(posts) => ("200 OK", JSON, relatorio_json(&analisar(posts))),
                    Err(e) => erro("400 Bad Request", &e),
                },
            }
        }
        ("GET", _) | ("POST", _) => erro("404 Not Found", "rota não existe neste outdoor"),
        _ => erro("405 Method Not Allowed", "método não suportado"),
    }
}

fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 619 · Ponte Social — outdoor da praça</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#fff3d6;
background:radial-gradient(900px 420px at 50% -60px,#2b3268 0,#141838 55%,#0a0d24 100%);min-height:100vh}
.estrela{position:fixed;width:3px;height:3px;border-radius:50%;background:#dbe4ff;opacity:.7}
.praca{max-width:1060px;margin:0 auto;padding:26px 18px 60px;position:relative}
.postes{display:flex;justify-content:space-between;padding:0 90px}
.poste{width:26px;height:64px;background:repeating-linear-gradient(180deg,#3a3f5c 0 8px,#2a2e48 8px 16px);border-radius:4px}
.outdoor{background:linear-gradient(180deg,#1d2350,#12173a);border:6px solid #f5b301;border-radius:18px;
box-shadow:0 0 44px #f5b30166,0 24px 50px #000a,inset 0 0 60px #0007;padding:18px 26px 24px;position:relative}
.marquise{display:flex;justify-content:space-between;padding:2px 4px 10px}
.lamp{width:17px;height:17px;border-radius:50%;background:#5c4a12;transition:all .18s}
.lamp.on{background:#ffd60a;box-shadow:0 0 16px 5px #ffd60a99}
.lamp.rosa.on{background:#ff8fa3;box-shadow:0 0 16px 5px #ff8fa399}
h1{margin:2px 0 0;text-align:center;font-size:52px;letter-spacing:6px;color:#ffe9a8;
text-shadow:0 0 18px #ffb703,0 3px 0 #8a5a00}
.sub{text-align:center;font-style:italic;color:#c7cdf5;margin:4px 0 18px;font-size:18px}
.contadores{display:flex;gap:18px;justify-content:center;flex-wrap:wrap}
.contador{text-align:center}
.rotulo{font-family:ui-monospace,Menlo,monospace;font-size:12px;letter-spacing:3px;color:#9fb0ff;margin-bottom:6px}
.digitos{display:flex;gap:3px;justify-content:center}
.dig{width:34px;height:52px;overflow:hidden;background:linear-gradient(180deg,#2e2e2e,#111 48%,#1c1c1c 52%,#000);
border:2px solid #777;border-radius:6px;position:relative}
.dig .fita{position:absolute;left:0;top:0;width:100%;transition:transform 1.1s cubic-bezier(.2,.8,.25,1)}
.dig .fita span{display:block;height:52px;line-height:52px;text-align:center;font-family:ui-monospace,Menlo,monospace;
font-size:34px;font-weight:700;color:#fff}
.dig.ponto{width:14px;background:none;border:none}
.dig.ponto .fita span{color:#ffd60a}
.melhor{margin:20px auto 4px;max-width:760px;text-align:center;background:#fff3d612;border:1px dashed #ffd60a88;
border-radius:12px;padding:12px 16px;font-size:18px}
.melhor b{color:#ffd60a}
.plataformas{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px;margin-top:26px}
.cartaz{background:linear-gradient(180deg,#fdf6e3,#f3e5c3);color:#26221a;border-radius:8px;padding:16px 18px;
box-shadow:0 14px 28px #0008;transform:rotate(-.6deg)}
.cartaz:nth-child(2){transform:rotate(.7deg)}.cartaz:nth-child(3){transform:rotate(-.3deg)}
.cartaz h2{margin:0 0 2px;font-size:26px}.cartaz .taxa{font-family:ui-monospace,monospace;color:#b45309;font-weight:700}
.barra{height:14px;background:#e5d9b8;border-radius:7px;margin:10px 0;overflow:hidden}
.barra i{display:block;height:100%;background:repeating-linear-gradient(45deg,#f59e0b 0 10px,#fbbf24 10px 20px)}
.cartaz p{margin:4px 0;font-size:15px}
.ranking,.colar{margin-top:26px;background:#0e1230cc;border:1px solid #3d4685;border-radius:14px;padding:18px 22px}
.ranking h2,.colar h2{margin:0 0 10px;color:#ffe9a8;letter-spacing:2px;font-size:22px}
table{width:100%;border-collapse:collapse;font-family:ui-monospace,Menlo,monospace;font-size:14px}
td,th{padding:6px 8px;border-bottom:1px solid #2b3268;text-align:left}td.n,th.n{text-align:right}
textarea{width:100%;min-height:110px;background:#0a0d24;color:#e8ecff;border:1px solid #3d4685;border-radius:10px;
padding:10px;font-family:ui-monospace,monospace;font-size:13px}
button{margin-top:10px;background:#f5b301;color:#241a00;border:none;border-radius:999px;padding:11px 26px;
font-family:Georgia,serif;font-size:17px;font-weight:700;cursor:pointer;box-shadow:0 4px 0 #8a5a00}
button:active{transform:translateY(3px);box-shadow:none}
.erro{color:#ff8fa3;min-height:20px;font-family:ui-monospace,monospace;font-size:14px}
.rodape{text-align:center;color:#8b96d9;margin-top:28px;font-size:14px;font-style:italic}
.banco{margin:34px auto 0;max-width:640px;text-align:center;color:#5f6bb3;font-size:13px;
border-top:6px solid #2a2e48;padding-top:8px;letter-spacing:4px}
</style></head><body>
<div class="praca">
 <div class="outdoor">
  <div class="marquise" id="marquise"></div>
  <h1>PONTE SOCIAL</h1>
  <p class="sub">métricas e posts num só lugar — outdoor nº 619 da praça · simulação local, dados de exemplo</p>
  <div class="contadores">
   <div class="contador"><div class="rotulo">ALCANCE TOTAL</div><div class="digitos" id="c-alcance"></div></div>
   <div class="contador"><div class="rotulo">ENGAJAMENTO</div><div class="digitos" id="c-eng"></div></div>
   <div class="contador"><div class="rotulo">SEGUIDORES</div><div class="digitos" id="c-seg"></div></div>
  </div>
  <div class="melhor" id="melhor">acendendo as lâmpadas…</div>
 </div>
 <div class="postes"><div class="poste"></div><div class="poste"></div></div>
 <div class="plataformas" id="plats"></div>
 <div class="ranking"><h2>★ RANKING DA PRAÇA — taxa de engajamento</h2>
  <table><thead><tr><th>#</th><th>Plataforma</th><th>Data</th><th>Post</th><th class="n">Taxa</th><th class="n">Engaj.</th><th class="n">Alcance</th></tr></thead>
  <tbody id="rank"></tbody></table></div>
 <div class="colar"><h2>COLE SEU CSV E REACENDA O OUTDOOR</h2>
  <p style="color:#c7cdf5;margin:0 0 8px">Cabeçalho: <code>plataforma,data,titulo,alcance,curtidas,comentarios,compartilhamentos,seguidores</code>. Nada sai da máquina.</p>
  <textarea id="csv" spellcheck="false"></textarea>
  <div class="erro" id="erro"></div>
  <button id="btn">Analisar no outdoor</button>
  <button id="btn-demo" style="background:#2b3268;color:#ffe9a8;box-shadow:0 4px 0 #141838">Voltar à demonstração</button>
 </div>
 <div class="banco">· BANCO DA PRAÇA · ARA 619 · 127.0.0.1:6190 ·</div>
 <p class="rodape">Ferramenta local e privada: sem contas, sem nuvem, sem telemetria. Integração externa só se você indicar URL/credencial no CLI.</p>
</div>
<script>
for(let i=0;i<70;i++){const e=document.createElement('div');e.className='estrela';
e.style.left=(Math.random()*100)+'vw';e.style.top=(Math.random()*46)+'vh';document.body.appendChild(e);}
const mq=document.getElementById('marquise'),lamps=[];
for(let i=0;i<26;i++){const l=document.createElement('div');l.className='lamp'+(i%2?' rosa':'');
mq.appendChild(l);lamps.push(l);}
let fase=0;setInterval(()=>{fase^=1;lamps.forEach((l,i)=>l.classList.toggle('on',(i%2)===fase));},420);
const fmt=n=>n.toLocaleString('pt-BR'),pct=v=>v.toFixed(2).replace('.',',')+'%';
function contador(id,valor){
  const el=document.getElementById(id);el.innerHTML='';
  fmt(valor).split('').forEach(ch=>{
    const d=document.createElement('div');d.className='dig'+(ch==='.'?' ponto':'');
    const f=document.createElement('div');f.className='fita';
    if(ch==='.'){f.innerHTML='<span>.</span>';}
    else{for(let k=0;k<=9;k++){const s=document.createElement('span');s.textContent=k;f.appendChild(s);}}
    d.appendChild(f);el.appendChild(d);
    if(ch!=='.')requestAnimationFrame(()=>requestAnimationFrame(()=>{
      f.style.transform='translateY(-'+(Number(ch)*52)+'px)';}));
  });
}
function mostrar(r){
  contador('c-alcance',r.alcance_total);contador('c-eng',r.engajamento_total);
  contador('c-seg',r.seguidores_atuais);
  const m=r.melhor_post;
  document.getElementById('melhor').innerHTML='★ Melhor post: <b>“'+m.titulo+'”</b> ('+m.plataforma+', '+
    m.data+') — taxa <b>'+pct(m.taxa)+'</b> · engajamento '+fmt(m.engajamento)+
    ' · taxa geral do outdoor <b>'+pct(r.taxa_geral)+'</b> · seguidores '+
    fmt(r.seguidores_iniciais)+' → '+fmt(r.seguidores_atuais)+' ('+(r.crescimento_total>=0?'+':'')+fmt(r.crescimento_total)+')';
  const max=Math.max(...r.por_plataforma.map(p=>p.alcance));
  document.getElementById('plats').innerHTML=r.por_plataforma.map(p=>
    '<div class="cartaz"><h2>'+p.plataforma+'</h2><div class="taxa">taxa '+pct(p.taxa)+'</div>'+
    '<div class="barra"><i style="width:'+Math.round(p.alcance/max*100)+'%"></i></div>'+
    '<p>'+p.posts+' posts · alcance <b>'+fmt(p.alcance)+'</b> (média '+fmt(Math.round(p.alcance_medio))+')</p>'+
    '<p>♥ '+fmt(p.curtidas)+' · 💬 '+fmt(p.comentarios)+' · ↗ '+fmt(p.compartilhamentos)+'</p>'+
    '<p>seguidores '+fmt(p.seguidores_inicial)+' → <b>'+fmt(p.seguidores_atual)+'</b> ('+
    (p.crescimento>=0?'+':'')+fmt(p.crescimento)+' / '+pct(p.crescimento_pct)+')</p></div>').join('');
  document.getElementById('rank').innerHTML=r.ranking.map((p,i)=>
    '<tr><td>'+(i+1)+'</td><td>'+p.plataforma+'</td><td>'+p.data+'</td><td>'+p.titulo+
    '</td><td class="n">'+pct(p.taxa)+'</td><td class="n">'+fmt(p.engajamento)+
    '</td><td class="n">'+fmt(p.alcance)+'</td></tr>').join('');
}
async function demo(){const r=await (await fetch('/api/demo')).json();mostrar(r);
  document.getElementById('erro').textContent='';}
document.getElementById('btn-demo').onclick=demo;
document.getElementById('btn').onclick=async()=>{
  const csv=document.getElementById('csv').value;
  const resp=await fetch('/api/analisar',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({csv})});
  const r=await resp.json();
  if(!resp.ok){document.getElementById('erro').textContent='⚠ '+r.erro;return;}
  document.getElementById('erro').textContent='';mostrar(r);
};
document.getElementById('csv').value=
'plataforma,data,titulo,alcance,curtidas,comentarios,compartilhamentos,seguidores\n'+
'Instagram,2026-12-10,Tour pela praça iluminada,27600,2890,264,231,21480\n'+
'TikTok,2026-12-11,Praça à noite,61400,9020,533,1370,42750';
demo();
</script></body></html>
"##;
