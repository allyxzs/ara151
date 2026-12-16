
//! CLI do ARA 151 — Música do Zero.
use ara151::grafico::grafico_svg;
use ara151::json::{parse_objeto, Valor};
use ara151::nucleo::{demo, montar_treino, Treino};
use ara151::web;
use std::process::ExitCode;

const AJUDA: &str = "ARA 151 — Música do Zero (ritmo, notas e ouvido musical para iniciantes)

Uso:
  ara151 demo                  treino demo determinístico (Dó maior, 90 BPM)
  ara151 treino <pedido.json>  treino a partir de {tonica, modo, bpm}
  ara151 grafico [arquivo]     gera o gráfico SVG (padrão: assets/grafico.svg)
  ara151 serve                 interface web em http://127.0.0.1:1510
  ara151 --version             versão";

fn imprimir(t: &Treino) {
    println!("Treino em {} {} · {} BPM", t.tonica, t.modo, t.ritmo.bpm);
    print!("Escala: ");
    for n in &t.escala {
        print!("{} ({:.1} Hz)  ", n.nome, n.frequencia);
    }
    println!("\nAcorde: {}", t.acorde.iter().map(|n| n.nome.as_str()).collect::<Vec<_>>().join(" + "));
    println!(
        "Ritmo: 1 tempo = {} ms · colcheia {} ms · semicocheia {} ms · compasso 4/4 = {} s",
        t.ritmo.ms_por_tempo, t.ritmo.ms_colcheia, t.ritmo.ms_semicocheia,
        t.ritmo.segundos_por_compasso_4_4
    );
    println!("Treino de ouvido ({} perguntas):", t.ouvido.len());
    for (i, p) in t.ouvido.iter().enumerate() {
        println!("  {}. {} → {}  (resposta: {})", i + 1, p.nota_a, p.nota_b, p.resposta);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let resultado: Result<(), String> = (|| {
        match cmd {
            "" | "-h" | "--help" | "ajuda" => println!("{AJUDA}"),
            "--version" => println!("ara151 {}", env!("CARGO_PKG_VERSION")),
            "demo" => {
                println!("ARA 151 · Música do Zero · demo 2026-12-16");
                imprimir(&demo());
            }
            "treino" => {
                let caminho = args.get(1).ok_or("uso: ara151 treino <pedido.json>")?;
                let texto = std::fs::read_to_string(caminho)
                    .map_err(|e| format!("não li {caminho}: {e}"))?;
                let m = parse_objeto(&texto)?;
                let tonica = match m.get("tonica") { Some(Valor::Texto(s)) => s.clone(), _ => "Dó".into() };
                let modo = match m.get("modo") { Some(Valor::Texto(s)) => s.clone(), _ => "maior".into() };
                let bpm = match m.get("bpm") { Some(Valor::Numero(v)) => *v as u32, _ => 90 };
                imprimir(&montar_treino(&tonica, &modo, bpm)?);
            }
            "grafico" => {
                let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                std::fs::write(destino, grafico_svg())
                    .map_err(|e| format!("não escrevi {destino}: {e}"))?;
                println!("gráfico escrito em {destino}");
            }
            "serve" => web::serve().map_err(|e| e.to_string())?,
            outro => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
        }
        Ok(())
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
