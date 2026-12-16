
use ara151::grafico::grafico_svg;
use ara151::json::parse_objeto;
use ara151::nucleo::*;
use ara151::web::{servir_em, treino_json, PAGINA};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn frequencias_conhecidas() {
    assert!((frequencia(69) - 440.0).abs() < 0.01); // Lá4
    assert!((frequencia(60) - 261.63).abs() < 0.01); // Dó4
    assert!((frequencia(72) - 2.0 * frequencia(60)).abs() < 0.01); // oitava dobra
}

#[test]
fn escala_de_do_maior() {
    let e = escala("Dó", "maior").unwrap();
    let nomes: Vec<&str> = e.iter().map(|n| n.nome.as_str()).collect();
    assert_eq!(nomes, ["Dó4", "Ré4", "Mi4", "Fá4", "Sol4", "Lá4", "Si4", "Dó5"]);
}

#[test]
fn modos_e_tonicas() {
    assert_eq!(escala("Lá", "menor").unwrap()[2].nome, "Dó5");
    assert_eq!(escala("Sol", "pentatonica").unwrap().len(), 6);
    assert_eq!(escala("Mi", "blues").unwrap().len(), 7);
    assert!(escala("H", "maior").is_err());
    assert!(escala("Dó", "dórico").is_err());
    assert_eq!(nota_para_classe("c#").unwrap(), 1);
}

#[test]
fn intervalos_e_acordes() {
    assert_eq!(nome_intervalo(7), "5ª justa");
    assert_eq!(nome_intervalo(4), "3ª maior");
    let maior: Vec<String> = acorde("Dó", false).unwrap().iter().map(|n| n.nome.clone()).collect();
    assert_eq!(maior, ["Dó4", "Mi4", "Sol4"]);
    let menor: Vec<String> = acorde("Lá", true).unwrap().iter().map(|n| n.nome.clone()).collect();
    assert_eq!(menor, ["Lá4", "Dó5", "Mi5"]);
}

#[test]
fn ritmo_calculado_e_validado() {
    let r = ritmo(90).unwrap();
    assert_eq!(r.ms_por_tempo, 666);
    assert_eq!(r.ms_colcheia, 333);
    assert!(ritmo(10).is_err());
    assert!(ritmo(300).is_err());
}

#[test]
fn ouvido_deterministico_com_resposta_nas_opcoes() {
    let a = treino_ouvido(151, 8);
    assert_eq!(a, treino_ouvido(151, 8));
    for p in &a {
        assert_eq!(p.opcoes.len(), 4);
        assert!(p.opcoes.contains(&p.resposta));
        assert_eq!(p.resposta, nome_intervalo(p.midi_b - p.midi_a));
    }
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(treino_json(&demo()), treino_json(&demo()));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("escala de Dó maior"));
    assert!(parse_objeto("{\"tonica\":\"Sol\",\"bpm\":76}").is_ok());
}

fn requisicao(porta: u16, req: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    resp
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || servir_em(listener));

    let health = requisicao(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("{\"ok\":true,\"agente\":\"ara151\",\"porta\":1510}"), "{health}");
    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Música do Zero"));
    assert!(pagina.contains("AudioContext"));
    let demo_resp = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo_resp.contains("\"tonica\":\"Dó\""));
    let corpo = "{\"tonica\":\"Sol\",\"modo\":\"pentatonica\",\"bpm\":76}";
    let post = requisicao(porta, &format!(
        "POST /api/treino HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo}", corpo.len()));
    assert!(post.contains("\"tonica\":\"Sol\""), "{post}");
    assert!(PAGINA.contains("teclado"));
}
