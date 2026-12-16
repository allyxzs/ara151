
//! Gráfico SVG determinístico: frequências da escala demo (Dó maior).
use crate::nucleo::demo;

pub fn grafico_svg() -> String {
    let d = demo();
    let maior = d.escala.iter().map(|n| n.frequencia).fold(0.0f64, f64::max);
    let mut barras = String::new();
    for (i, n) in d.escala.iter().enumerate() {
        let x = 60 + i * 104;
        let h = (n.frequencia / maior * 300.0).round() as i32;
        let y = 420 - h;
        barras.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"72\" height=\"{h}\" rx=\"14\" fill=\"#a855f7\"/>\
             <text x=\"{}\" y=\"452\" fill=\"#f3e8ff\" font-size=\"17\" text-anchor=\"middle\">{}</text>\
             <text x=\"{}\" y=\"{}\" fill=\"#d8b4fe\" font-size=\"14\" text-anchor=\"middle\">{:.0} Hz</text>",
            x + 36, n.nome, x + 36, y - 10, n.frequencia
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"920\" height=\"500\" viewBox=\"0 0 920 500\">\
         <rect width=\"920\" height=\"500\" fill=\"#0a0614\"/>\
         <text x=\"40\" y=\"48\" fill=\"#ffffff\" font-size=\"26\" font-weight=\"bold\">ARA 151 · escala de Dó maior</text>\
         <text x=\"40\" y=\"76\" fill=\"#b79fd6\" font-size=\"15\">frequência de cada nota (Hz) — cada oitava dobra a frequência</text>\
         {barras}</svg>\n"
    )
}
