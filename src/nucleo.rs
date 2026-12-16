
//! Núcleo musical: notas, frequências, escalas, intervalos, acordes e ritmo.

pub const NOMES: [&str; 12] = [
    "Dó", "Dó#", "Ré", "Ré#", "Mi", "Fá", "Fá#", "Sol", "Sol#", "Lá", "Lá#", "Si",
];
pub const MODOS: [&str; 4] = ["maior", "menor", "pentatonica", "blues"];

pub fn nota_para_classe(nome: &str) -> Result<i32, String> {
    let n = nome.trim().to_lowercase();
    let mapa: &[(&str, i32)] = &[
        ("dó", 0), ("do", 0), ("c", 0), ("dó#", 1), ("do#", 1), ("c#", 1), ("réb", 1),
        ("ré", 2), ("re", 2), ("d", 2), ("ré#", 3), ("re#", 3), ("d#", 3), ("mib", 3),
        ("mi", 4), ("e", 4), ("fá", 5), ("fa", 5), ("f", 5), ("fá#", 6), ("fa#", 6),
        ("f#", 6), ("solb", 6), ("sol", 7), ("g", 7), ("sol#", 8), ("g#", 8),
        ("láb", 8), ("lá", 9), ("la", 9), ("a", 9), ("lá#", 10), ("la#", 10),
        ("a#", 10), ("sib", 10), ("si", 11), ("b", 11),
    ];
    mapa.iter()
        .find(|(k, _)| *k == n)
        .map(|(_, v)| *v)
        .ok_or_else(|| format!("nota desconhecida: {nome} (use Dó, Ré, Mi, Fá, Sol, Lá ou Si, com # se quiser)"))
}

/// Frequência em Hz de uma nota MIDI (Lá4 = 69 = 440 Hz, temperamento igual).
pub fn frequencia(midi: i32) -> f64 {
    440.0 * 2f64.powf((midi - 69) as f64 / 12.0)
}

pub fn nome_midi(midi: i32) -> String {
    format!("{}{}", NOMES[midi.rem_euclid(12) as usize], midi.div_euclid(12) - 1)
}

fn passos(modo: &str) -> Result<&'static [i32], String> {
    match modo {
        "maior" => Ok(&[0, 2, 4, 5, 7, 9, 11, 12]),
        "menor" => Ok(&[0, 2, 3, 5, 7, 8, 10, 12]),
        "pentatonica" => Ok(&[0, 2, 4, 7, 9, 12]),
        "blues" => Ok(&[0, 3, 5, 6, 7, 10, 12]),
        _ => Err(format!("modo deve ser um de: {}", MODOS.join(", "))),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NotaEscala {
    pub nome: String,
    pub midi: i32,
    pub frequencia: f64,
    pub grau: usize,
}

/// Escala a partir da tônica na oitava 4 (Dó4 = MIDI 60).
pub fn escala(tonica: &str, modo: &str) -> Result<Vec<NotaEscala>, String> {
    let base = 60 + nota_para_classe(tonica)?;
    Ok(passos(modo)?
        .iter()
        .enumerate()
        .map(|(i, p)| NotaEscala {
            nome: nome_midi(base + p),
            midi: base + p,
            frequencia: (frequencia(base + p) * 100.0).round() / 100.0,
            grau: i + 1,
        })
        .collect())
}

pub fn nome_intervalo(semitons: i32) -> &'static str {
    match semitons.rem_euclid(12) {
        0 => "uníssono/oitava",
        1 => "2ª menor",
        2 => "2ª maior",
        3 => "3ª menor",
        4 => "3ª maior",
        5 => "4ª justa",
        6 => "trítono",
        7 => "5ª justa",
        8 => "6ª menor",
        9 => "6ª maior",
        10 => "7ª menor",
        _ => "7ª maior",
    }
}

/// Tríade (tônica, terça, quinta) maior ou menor.
pub fn acorde(tonica: &str, menor: bool) -> Result<Vec<NotaEscala>, String> {
    let base = 60 + nota_para_classe(tonica)?;
    let terca = if menor { 3 } else { 4 };
    Ok([0, terca, 7]
        .iter()
        .enumerate()
        .map(|(i, p)| NotaEscala {
            nome: nome_midi(base + p),
            midi: base + p,
            frequencia: (frequencia(base + p) * 100.0).round() / 100.0,
            grau: i + 1,
        })
        .collect())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ritmo {
    pub bpm: u32,
    pub ms_por_tempo: u32,
    pub ms_colcheia: u32,
    pub ms_semicocheia: u32,
    pub segundos_por_compasso_4_4: f64,
}

pub fn ritmo(bpm: u32) -> Result<Ritmo, String> {
    if !(30..=240).contains(&bpm) {
        return Err("bpm deve estar entre 30 e 240".into());
    }
    let ms = 60_000 / bpm;
    Ok(Ritmo {
        bpm,
        ms_por_tempo: ms,
        ms_colcheia: ms / 2,
        ms_semicocheia: ms / 4,
        segundos_por_compasso_4_4: (4.0 * 60.0 / bpm as f64 * 100.0).round() / 100.0,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct PerguntaOuvido {
    pub nota_a: String,
    pub midi_a: i32,
    pub nota_b: String,
    pub midi_b: i32,
    pub resposta: String,
    pub opcoes: Vec<String>,
}

/// Treino de ouvido determinístico: mesma semente, mesmas perguntas.
pub fn treino_ouvido(semente: u64, quantidade: usize) -> Vec<PerguntaOuvido> {
    let mut estado = semente.max(1);
    let mut proximo = move || {
        estado ^= estado << 13;
        estado ^= estado >> 7;
        estado ^= estado << 17;
        estado
    };
    (0..quantidade)
        .map(|_| {
            let a = 60 + (proximo() % 12) as i32;
            let salto = 1 + (proximo() % 11) as i32;
            let b = a + salto;
            let resposta = nome_intervalo(salto).to_string();
            let mut opcoes = vec![resposta.clone()];
            while opcoes.len() < 4 {
                let cand = nome_intervalo(1 + (proximo() % 11) as i32).to_string();
                if !opcoes.contains(&cand) {
                    opcoes.push(cand);
                }
            }
            // embaralha deterministicamente
            for i in (1..opcoes.len()).rev() {
                let j = (proximo() % (i as u64 + 1)) as usize;
                opcoes.swap(i, j);
            }
            PerguntaOuvido {
                nota_a: nome_midi(a),
                midi_a: a,
                nota_b: nome_midi(b),
                midi_b: b,
                resposta,
                opcoes,
            }
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct Treino {
    pub tonica: String,
    pub modo: String,
    pub escala: Vec<NotaEscala>,
    pub acorde: Vec<NotaEscala>,
    pub ritmo: Ritmo,
    pub ouvido: Vec<PerguntaOuvido>,
}

pub fn montar_treino(tonica: &str, modo: &str, bpm: u32) -> Result<Treino, String> {
    Ok(Treino {
        tonica: NOMES[nota_para_classe(tonica)? as usize].to_string(),
        modo: modo.to_string(),
        escala: escala(tonica, modo)?,
        acorde: acorde(tonica, modo == "menor")?,
        ritmo: ritmo(bpm)?,
        ouvido: treino_ouvido(151, 8),
    })
}

pub fn demo() -> Treino {
    montar_treino("Dó", "maior", 90).expect("demo válida")
}
