//! Servidor web local (só 127.0.0.1) e a página do parque de demolição.
//! Sem CDN, sem fontes externas: HTML/CSS/JS inline, 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{resultado_demo, PLANO_DEMO};
use crate::json::{campo_string, escapar, resultado_json};
use crate::nucleo::{analisar_plano, fmt1, fmt2, simular};

pub const PORTA_PADRAO: u16 = 7300;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 730 · Chaos Testing — parque em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (status, JSON, format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"status\":\"ok\",\"agente\":\"ara730\",\"nome\":\"Chaos Testing\",\"porta\":7300}".to_string(),
        ),
        ("GET", "/api/demo") => {
            let (p, r) = resultado_demo();
            ("200 OK", JSON, resultado_json(&p, &r))
        }
        ("GET", "/api/plano") => ("200 OK", "text/plain; charset=utf-8", PLANO_DEMO.to_string()),
        ("POST", "/api/simular") => {
            // Aceita JSON {"plano":"..."} ou o plano em texto puro.
            let texto = campo_string(corpo, "plano").unwrap_or_else(|| corpo.to_string());
            match analisar_plano(&texto) {
                Ok(p) => {
                    let r = simular(&p);
                    ("200 OK", JSON, resultado_json(&p, &r))
                }
                Err(e) => erro("400 Bad Request", &e),
            }
        }
        _ => erro("404 Not Found", "rota não encontrada"),
    }
}

fn pagina() -> String {
    let (p, r) = resultado_demo();
    // Barras da série (erro por minuto) desenhadas no servidor.
    let max_erro = r.minutos.iter().map(|m| m.erro_pct).fold(0.5f64, f64::max);
    let mut barras = String::new();
    for m in &r.minutos {
        let alt = (m.erro_pct / max_erro * 100.0).max(2.0);
        let cor = if m.falhas_ativas > 0 { "#d93a2b" } else { "#8a7a5c" };
        barras.push_str(&format!(
            "<i style=\"height:{:.0}%;background:{}\" title=\"min {}: erro {}%\"></i>",
            alt,
            cor,
            m.minuto,
            fmt2(m.erro_pct)
        ));
    }
    let alertas: String = r
        .alertas
        .iter()
        .map(|a| format!("<li>{}</li>", escapar_html(a)))
        .collect();
    format!(
        r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 730 · Chaos Testing — parque de demolição controlada</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;font-family:Verdana,Geneva,sans-serif;background:#d8c49a;color:#2b2118}}
.cordao{{height:22px;background:repeating-linear-gradient(45deg,#d93a2b 0 26px,#f7f2e4 26px 52px);border-top:3px solid #2b2118;border-bottom:3px solid #2b2118}}
.chao{{background:linear-gradient(#b7d3e8 0 46%,#cbb27f 46% 100%);padding:18px 14px 6px}}
.placa{{max-width:980px;margin:0 auto;background:#f7f2e4;border:4px solid #2b2118;box-shadow:8px 8px 0 #2b211866;padding:16px 22px;transform:rotate(-.4deg)}}
h1{{font-family:"Courier New",monospace;margin:0;font-size:30px;letter-spacing:1px}}
h1 b{{color:#d93a2b}}.sub{{margin:4px 0 0;font-size:14px}}
.cena{{max-width:980px;margin:16px auto 0;display:flex;gap:14px;align-items:flex-end;flex-wrap:wrap}}
.predio{{background:#e8ddc4;border:3px solid #2b2118;width:150px;padding:10px 8px 14px;text-align:center;position:relative}}
.predio:before{{content:"";position:absolute;inset:8px;background:repeating-linear-gradient(#20536e33 0 14px,transparent 14px 28px),repeating-linear-gradient(90deg,#20536e33 0 18px,transparent 18px 36px)}}
.alvo{{width:74px;height:74px;margin:6px auto;border-radius:50%;background:radial-gradient(circle,#d93a2b 0 18%,#f7f2e4 18% 38%,#d93a2b 38% 58%,#f7f2e4 58% 78%,#d93a2b 78%);border:3px solid #2b2118;position:relative}}
.predio span{{position:relative;font-family:"Courier New",monospace;font-weight:bold;font-size:13px;background:#f7f2e4;padding:1px 5px}}
.guindaste{{flex:1;min-width:220px;text-align:center;font-family:"Courier New",monospace}}
.bola{{width:88px;height:88px;border-radius:50%;background:radial-gradient(circle at 32% 28%,#9aa3ab,#3c434a 70%);border:3px solid #2b2118;margin:0 auto;animation:balanco 3.2s ease-in-out infinite alternate;transform-origin:50% -120px}}
@keyframes balanco{{from{{transform:rotate(9deg)}}to{{transform:rotate(-9deg)}}}}
.cabo{{width:4px;height:110px;background:#2b2118;margin:0 auto}}
.braco{{height:10px;background:repeating-linear-gradient(90deg,#e07b24 0 18px,#2b2118 18px 22px);border:2px solid #2b2118}}
.perigo{{display:inline-block;background:#f2c230;border:3px solid #2b2118;padding:5px 14px;font-family:"Courier New",monospace;font-weight:bold;transform:rotate(1.2deg)}}
main{{max-width:980px;margin:16px auto 26px;padding:0 14px}}
.painel{{background:#f7f2e4;border:3px solid #2b2118;box-shadow:6px 6px 0 #2b211855;padding:16px 20px;margin-bottom:16px}}
.painel h2{{font-family:"Courier New",monospace;margin:0 0 10px;font-size:19px}}
.numeros{{display:flex;gap:12px;flex-wrap:wrap}}
.num{{border:2px dashed #8a7a5c;padding:8px 12px;min-width:140px;background:#fffdf4}}
.num b{{display:block;font-family:"Courier New",monospace;font-size:24px;color:#20536e}}
.num small{{font-size:11px;text-transform:uppercase;letter-spacing:1px}}
.veredito{{font-family:"Courier New",monospace;font-weight:bold;font-size:20px;color:#1e6b3a}}
.serie{{display:flex;align-items:flex-end;gap:1px;height:110px;border-bottom:3px solid #2b2118;margin-top:10px}}
.serie i{{flex:1;display:block;min-height:2px}}
.legenda{{font-size:12px;margin-top:6px}}
textarea{{width:100%;min-height:230px;font-family:"Courier New",monospace;font-size:13px;background:#fffdf4;border:2px solid #2b2118;padding:10px}}
button{{background:#d93a2b;color:#fff;border:3px solid #2b2118;box-shadow:4px 4px 0 #2b2118;font-family:"Courier New",monospace;font-weight:bold;font-size:16px;padding:10px 20px;cursor:pointer;margin-top:10px}}
button:active{{transform:translate(3px,3px);box-shadow:1px 1px 0 #2b2118}}
#saida{{white-space:pre-wrap;font-family:"Courier New",monospace;font-size:13px;background:#2b2118;color:#f2c230;padding:12px;margin-top:12px;display:none}}
ul{{margin:6px 0}}footer{{text-align:center;font-size:12px;padding:0 14px 22px}}
</style></head><body>
<div class="cordao"></div>
<div class="chao">
 <div class="placa"><h1>ARA 730 · <b>CHAOS TESTING</b></h1>
 <p class="sub">Parque de demolição controlada: quebre de propósito, dentro do cordão, com hipótese, raio de impacto e rollback — primeiro na simulação local, que não toca em nada de verdade.</p></div>
 <div class="cena">
  <div class="predio"><span>réplica 1</span><div class="alvo"></div><span>latência</span></div>
  <div class="predio"><span>réplica 2</span><div class="alvo"></div><span>erros</span></div>
  <div class="guindaste"><div class="braco"></div><div class="cabo"></div><div class="bola"></div>
  <p><span class="perigo">⚠ DEMOLIÇÃO SIMULADA — AFASTE-SE DO SLO</span></p></div>
  <div class="predio"><span>réplica 3</span><div class="alvo"></div><span>queda</span></div>
 </div>
</div>
<div class="cordao"></div>
<main>
 <section class="painel"><h2>Quadro da obra — plano de demonstração</h2>
  <p><b>Alvo:</b> {alvo}<br><b>Hipótese:</b> {hipotese}<br><b>Rollback:</b> {rollback}</p>
  <div class="numeros">
   <div class="num"><small>disponibilidade</small><b>{disp}%</b>SLO {slo}%</div>
   <div class="num"><small>p95</small><b>{p95} ms</b>limiar {limiar} ms</div>
   <div class="num"><small>taxa de erro</small><b>{erro}%</b>{erros} erros / {req} req</div>
   <div class="num"><small>queima do orçamento</small><b>{queima}%</b>taxa {taxa}x</div>
  </div>
  <p class="veredito">Veredito da hipótese: {veredito}</p>
  <ul>{alertas}</ul>
  <div class="serie">{barras}</div>
  <p class="legenda">Taxa de erro por minuto (60 min, seed {seed}). Barras vermelhas = falha ativa no minuto.</p>
 </section>
 <section class="painel"><h2>Detone outro plano (simulação local)</h2>
  <p>Edite o plano e aperte o botão. Travas: sem rollback ou raio de impacto acima de 50% = <b>BLOQUEADO</b>. Nada sai desta máquina.</p>
  <textarea id="plano">{plano}</textarea>
  <button id="detonar">💥 DETONAR (simular)</button>
  <div id="saida"></div>
 </section>
</main>
<footer>ARA 730 · local e privado · 127.0.0.1:7300 · API: GET /api/health · GET /api/demo · POST /api/simular</footer>
<script>
document.getElementById('detonar').onclick=async()=>{{
 const saida=document.getElementById('saida');saida.style.display='block';saida.textContent='detonando na simulação…';
 try{{
  const r=await fetch('/api/simular',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{plano:document.getElementById('plano').value}})}});
  const j=await r.json();
  if(j.erro){{saida.textContent='Erro no plano: '+j.erro;return;}}
  const f=(v,c)=>v.toFixed(c).replace('.',',');
  saida.textContent='Veredito: '+j.veredito+'\ndisponibilidade '+f(j.disponibilidade_pct,2)+'% (SLO '+f(j.slo_pct,2)+'%) · p95 '+f(j.p95_ms,1)+' ms · erro '+f(j.erro_pct,2)+'%'
   +'\nqueima '+f(j.queima_pct,1)+'% do orçamento ('+f(j.orcamento_erros,1)+' erros) · taxa '+f(j.taxa_queima,2)+'x'
   +(j.bloqueios.length?'\nBLOQUEIOS:\n- '+j.bloqueios.join('\n- '):'')
   +(j.alertas.length?'\nalertas:\n- '+j.alertas.join('\n- '):'');
 }}catch(e){{saida.textContent='Falha ao chamar a API local: '+e;}}
}};
</script></body></html>"##,
        alvo = escapar_html(&p.alvo),
        hipotese = escapar_html(&p.hipotese),
        rollback = escapar_html(&p.rollback),
        disp = fmt2(r.disponibilidade_pct),
        slo = fmt2(p.slo_pct),
        p95 = fmt1(r.p95_ms),
        limiar = fmt1(p.limiar_p95_ms),
        erro = fmt2(r.erro_pct),
        erros = fmt1(r.total_erros),
        req = r.total_requisicoes,
        queima = fmt1(r.queima_pct),
        taxa = fmt2(r.taxa_queima),
        veredito = r.veredito,
        alertas = alertas,
        barras = barras,
        seed = p.seed,
        plano = escapar_html(PLANO_DEMO),
    )
}

fn escapar_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
