
//! Servidor local (127.0.0.1:1510) e página com piano tocável (WebAudio).
use crate::grafico::grafico_svg;
use crate::json::{escapar, parse_objeto, Valor};
use crate::nucleo::{demo, montar_treino, NotaEscala, Treino};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub const PORTA: u16 = 1510;

fn notas_json(notas: &[NotaEscala]) -> String {
    let itens: Vec<String> = notas
        .iter()
        .map(|n| format!(
            "{{\"nome\":\"{}\",\"midi\":{},\"frequencia\":{},\"grau\":{}}}",
            escapar(&n.nome), n.midi, n.frequencia, n.grau
        ))
        .collect();
    format!("[{}]", itens.join(","))
}

pub fn treino_json(t: &Treino) -> String {
    let ouvido: Vec<String> = t
        .ouvido
        .iter()
        .map(|p| format!(
            "{{\"nota_a\":\"{}\",\"midi_a\":{},\"nota_b\":\"{}\",\"midi_b\":{},\"resposta\":\"{}\",\"opcoes\":[{}]}}",
            escapar(&p.nota_a), p.midi_a, escapar(&p.nota_b), p.midi_b,
            escapar(&p.resposta),
            p.opcoes.iter().map(|o| format!("\"{}\"", escapar(o))).collect::<Vec<_>>().join(",")
        ))
        .collect();
    format!(
        "{{\"agente\":\"ara151\",\"tonica\":\"{}\",\"modo\":\"{}\",\"escala\":{},\"acorde\":{},\
         \"ritmo\":{{\"bpm\":{},\"ms_por_tempo\":{},\"ms_colcheia\":{},\"ms_semicocheia\":{},\"segundos_por_compasso_4_4\":{}}},\
         \"ouvido\":[{}]}}",
        escapar(&t.tonica), escapar(&t.modo), notas_json(&t.escala), notas_json(&t.acorde),
        t.ritmo.bpm, t.ritmo.ms_por_tempo, t.ritmo.ms_colcheia, t.ritmo.ms_semicocheia,
        t.ritmo.segundos_por_compasso_4_4, ouvido.join(",")
    )
}

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

fn atender(mut stream: TcpStream) {
    let mut buf = [0u8; 8192];
    let n = stream.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut partes = req.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let linha = cabecalho.lines().next().unwrap_or("");
    let mut it = linha.split_whitespace();
    let metodo = it.next().unwrap_or("");
    let rota = it.next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") | ("GET", "/index.html") => responder(&mut stream, "200 OK", "text/html", PAGINA),
        ("GET", "/api/health") => responder(&mut stream, "200 OK", "application/json",
            "{\"ok\":true,\"agente\":\"ara151\",\"porta\":1510}"),
        ("GET", "/api/demo") => responder(&mut stream, "200 OK", "application/json", &treino_json(&demo())),
        ("GET", "/api/grafico.svg") => responder(&mut stream, "200 OK", "image/svg+xml", &grafico_svg()),
        ("POST", "/api/treino") => {
            let resultado = parse_objeto(corpo).and_then(|m| {
                let tonica = match m.get("tonica") { Some(Valor::Texto(s)) => s.clone(), _ => "Dó".into() };
                let modo = match m.get("modo") { Some(Valor::Texto(s)) => s.clone(), _ => "maior".into() };
                let bpm = match m.get("bpm") { Some(Valor::Numero(v)) => *v as u32, _ => 90 };
                montar_treino(&tonica, &modo, bpm)
            });
            match resultado {
                Ok(t) => responder(&mut stream, "200 OK", "application/json", &treino_json(&t)),
                Err(e) => responder(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"erro\":\"{}\"}}", escapar(&e))),
            }
        }
        _ => responder(&mut stream, "404 Not Found", "application/json", "{\"erro\":\"rota não encontrada\"}"),
    }
}

pub fn servir_em(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || atender(s));
        }
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 151 Música do Zero em http://127.0.0.1:{PORTA} (Ctrl+C para sair)");
    servir_em(listener);
    Ok(())
}

pub const PAGINA: &str = r##"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 151 · Música do Zero</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#f3e8ff;
background:radial-gradient(900px 520px at 90% -10%,#3b0764 0,transparent 60%),
radial-gradient(700px 500px at -10% 110%,#2a0a4a 0,transparent 55%),#07030f}
header{display:flex;justify-content:space-between;align-items:center;padding:20px 28px;flex-wrap:wrap;gap:12px}
.logo{font-weight:800;font-size:22px}.logo b{color:#c084fc}
nav{display:flex;gap:8px}nav a{color:#f3e8ff;text-decoration:none;padding:8px 16px;border:1px solid #ffffff2a;
border-radius:999px;background:#ffffff10}nav a.on{background:#a855f7;color:#160626;font-weight:700;border-color:#a855f7}
main{max-width:1180px;margin:0 auto;padding:8px 24px 44px}
.card{background:#ffffff0d;border:1px solid #ffffff1f;border-radius:26px;padding:24px;backdrop-filter:blur(14px);
box-shadow:0 18px 50px #00000066;margin-bottom:20px}
h1{font-size:clamp(30px,4.5vw,52px);margin:0 0 8px;line-height:1.05}h1 span{color:#c084fc}
.sub{color:#cdb8e8}.big{font-size:64px;font-weight:800;line-height:1}
button{background:#a855f7;color:#160626;border:0;border-radius:999px;padding:12px 24px;font-weight:800;
cursor:pointer;font-size:16px}button.ghost{background:#ffffff14;color:#f3e8ff;border:1px solid #ffffff2a}
button.certo{background:#4ade80}button.errado{background:#f87171}
select,input{background:#170b2a;color:#f3e8ff;border:1px solid #ffffff2a;border-radius:12px;padding:10px}
label{display:block;margin:12px 0 6px;color:#cdb8e8;font-size:14px}
.piano{position:relative;display:flex;height:230px;margin:18px 0 6px;user-select:none}
.tecla{flex:1;background:linear-gradient(#fff,#e9e2f5);border:1px solid #2a1545;border-radius:0 0 10px 10px;
display:flex;align-items:flex-end;justify-content:center;padding-bottom:12px;color:#3b0764;font-weight:700;cursor:pointer}
.tecla:active,.tecla.tocando{background:linear-gradient(#e9d5ff,#c084fc)}
.preta{position:absolute;top:0;width:4.2%;height:142px;background:linear-gradient(#3b2a55,#0d0618);
border-radius:0 0 8px 8px;z-index:2;cursor:pointer;border:1px solid #000}
.preta:active,.preta.tocando{background:linear-gradient(#a855f7,#6b21a8)}
.grid{display:grid;grid-template-columns:1fr 1fr;gap:20px}@media(max-width:860px){.grid{grid-template-columns:1fr}}
.pill{display:inline-block;padding:3px 12px;border-radius:999px;background:#a855f726;color:#d8b4fe;font-size:13px;margin:2px}
#pulso{width:26px;height:26px;border-radius:50%;background:#ffffff22;display:inline-block;vertical-align:middle;margin-left:12px}
#pulso.on{background:#c084fc;box-shadow:0 0 22px #a855f7}
</style></head><body>
<header><div class="logo">ARA <b>151</b> · Música do Zero</div>
<nav><a class="on" href="#piano">Piano</a><a href="#ouvido">Ouvido</a><a href="#ritmo">Ritmo</a></nav></header>
<main>
<section class="card" id="piano">
<h1>Toque. Ouça. <span>Entenda.</span></h1>
<p class="sub">Ritmo, notas e ouvido musical para quem está começando do zero — som gerado
no seu navegador (WebAudio), nada sai da sua máquina.</p>
<div class="piano" id="teclado"></div>
<p><button id="tocar-escala">▶ Tocar a escala</button>
<button class="ghost" id="tocar-acorde">Tocar o acorde</button>
<span class="pill" id="ultima">clique numa tecla</span></p>
<div id="escala-notas"></div>
</section>
<section class="grid">
<div class="card">
<h2>Montar treino</h2>
<label>Tônica</label><select id="tonica"></select>
<label>Modo</label><select id="modo"><option value="maior">Maior</option>
<option value="menor">Menor natural</option><option value="pentatonica">Pentatônica</option>
<option value="blues">Blues</option></select>
<label>Andamento (BPM)</label><input id="bpm" type="number" value="90" min="30" max="240">
<p><button id="montar">Montar treino</button></p>
<p class="sub" id="resumo"></p>
</div>
<div class="card" id="ritmo">
<h2>Ritmo <span id="pulso"></span></h2>
<div class="big"><span id="bpm-big">90</span> <small style="font-size:20px;color:#d8b4fe">BPM</small></div>
<p class="sub" id="ritmo-info"></p>
<p><button id="metronomo">▶ Metrônomo</button></p>
</div>
</section>
<section class="card" id="ouvido">
<h2>Treino de ouvido: que intervalo é esse?</h2>
<p class="sub">Ouça as duas notas e escolha a distância entre elas. Placar: <strong id="placar">0/0</strong></p>
<p><button id="ouvir">▶ Ouvir as duas notas</button></p>
<p id="opcoes"></p><p class="sub" id="feedback"></p>
</section>
<section class="card"><h2>API local</h2>
<p class="sub">GET /api/health · GET /api/demo · POST /api/treino — só em 127.0.0.1:1510.</p></section>
</main>
<script>
const $=id=>document.getElementById(id);
const NOMES=['Dó','Dó#','Ré','Ré#','Mi','Fá','Fá#','Sol','Sol#','Lá','Lá#','Si'];
let ctx=null,treino=null,pergunta=0,acertos=0,total=0,metro=null;
function audio(){if(!ctx)ctx=new (window.AudioContext||window.webkitAudioContext)();return ctx;}
function tocar(midi,quando=0,dur=0.9){
  const ac=audio(),t=ac.currentTime+quando;
  const o=ac.createOscillator(),g=ac.createGain();
  o.type='triangle';o.frequency.value=440*Math.pow(2,(midi-69)/12);
  g.gain.setValueAtTime(0.0001,t);g.gain.exponentialRampToValueAtTime(0.32,t+0.02);
  g.gain.exponentialRampToValueAtTime(0.0001,t+dur);
  o.connect(g).connect(ac.destination);o.start(t);o.stop(t+dur+0.05);
  const el=document.querySelector('[data-midi="'+midi+'"]');
  if(el)setTimeout(()=>{el.classList.add('tocando');setTimeout(()=>el.classList.remove('tocando'),dur*700);},quando*1000);
  $('ultima').textContent=NOMES[midi%12]+(Math.floor(midi/12)-1)+' · '+(440*Math.pow(2,(midi-69)/12)).toFixed(1)+' Hz';
}
// piano Dó4 (60) a Si5 (83)
(function(){
  const t=$('teclado');let brancas=0;
  for(let m=60;m<=83;m++){
    const preta=NOMES[m%12].includes('#');
    if(!preta){const d=document.createElement('div');d.className='tecla';d.dataset.midi=m;
      d.textContent=NOMES[m%12];d.onclick=()=>tocar(m);t.appendChild(d);brancas++;}
  }
  let b=0;
  for(let m=60;m<=83;m++){
    if(!NOMES[m%12].includes('#')){b++;continue;}
    const d=document.createElement('div');d.className='preta';d.dataset.midi=m;
    d.style.left='calc('+(b/brancas*100)+'% - 2.1%)';d.onclick=()=>tocar(m);t.appendChild(d);
  }
  $('tonica').innerHTML=NOMES.map(n=>'<option'+(n==='Dó'?' selected':'')+'>'+n+'</option>').join('');
})();
function carregar(t){
  treino=t;pergunta=0;
  $('escala-notas').innerHTML=t.escala.map(n=>'<span class="pill">'+n.grau+' · '+n.nome+' · '+n.frequencia.toFixed(0)+' Hz</span>').join('');
  $('resumo').textContent='Escala de '+t.tonica+' '+t.modo+': '+t.escala.map(n=>n.nome).join(' – ')+
    ' · acorde: '+t.acorde.map(n=>n.nome).join(' + ');
  $('bpm-big').textContent=t.ritmo.bpm;
  $('ritmo-info').textContent='1 tempo = '+t.ritmo.ms_por_tempo+' ms · colcheia '+t.ritmo.ms_colcheia+
    ' ms · semicocheia '+t.ritmo.ms_semicocheia+' ms · compasso 4/4 = '+t.ritmo.segundos_por_compasso_4_4+' s';
  novaPergunta();
}
function novaPergunta(){
  const p=treino.ouvido[pergunta%treino.ouvido.length];
  $('feedback').textContent='Pergunta '+(pergunta+1)+' de '+treino.ouvido.length;
  $('opcoes').innerHTML='';
  p.opcoes.forEach(o=>{const b=document.createElement('button');b.className='ghost';b.textContent=o;
    b.style.margin='4px';b.onclick=()=>{total++;
      if(o===p.resposta){acertos++;b.className='certo';$('feedback').textContent='Isso! '+p.nota_a+' → '+p.nota_b+' é '+p.resposta+'.';}
      else{b.className='errado';$('feedback').textContent='Era '+p.resposta+' ('+p.nota_a+' → '+p.nota_b+'). Ouça de novo e tente a próxima.';}
      $('placar').textContent=acertos+'/'+total;pergunta++;setTimeout(novaPergunta,1600);};
    $('opcoes').appendChild(b);});
}
$('ouvir').onclick=()=>{const p=treino.ouvido[pergunta%treino.ouvido.length];tocar(p.midi_a);tocar(p.midi_b,0.85);};
$('tocar-escala').onclick=()=>treino.escala.forEach((n,i)=>tocar(n.midi,i*0.42));
$('tocar-acorde').onclick=()=>treino.acorde.forEach(n=>tocar(n.midi,0,1.6));
$('montar').onclick=async()=>{
  const r=await fetch('/api/treino',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({tonica:$('tonica').value,modo:$('modo').value,bpm:+$('bpm').value})});
  const d=await r.json();if(d.erro){alert(d.erro);return;}carregar(d);
};
$('metronomo').onclick=()=>{
  if(metro){clearInterval(metro);metro=null;$('metronomo').textContent='▶ Metrônomo';$('pulso').className='';return;}
  $('metronomo').textContent='⏸ Parar';let tempo=0;
  const bate=()=>{tocar(tempo%4===0?96:91,0,0.12);$('pulso').className='on';
    setTimeout(()=>$('pulso').className='',130);tempo++;};
  bate();metro=setInterval(bate,treino.ritmo.ms_por_tempo);
};
fetch('/api/demo').then(r=>r.json()).then(carregar);
</script></body></html>
"##;
