
//! JSON mínimo (objeto plano string/número/bool) — sem crates externas.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Texto(String),
    Numero(f64),
    Bool(bool),
}

pub fn parse_objeto(s: &str) -> Result<BTreeMap<String, Valor>, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    let pular = |i: &mut usize| {
        while *i < chars.len() && chars[*i].is_whitespace() {
            *i += 1;
        }
    };
    pular(&mut i);
    if i >= chars.len() || chars[i] != '{' {
        return Err("esperado objeto JSON".into());
    }
    i += 1;
    let mut mapa = BTreeMap::new();
    loop {
        pular(&mut i);
        if i < chars.len() && chars[i] == '}' {
            break;
        }
        let chave = parse_texto(&chars, &mut i)?;
        pular(&mut i);
        if i >= chars.len() || chars[i] != ':' {
            return Err("esperado ':'".into());
        }
        i += 1;
        pular(&mut i);
        let valor = if i < chars.len() && chars[i] == '"' {
            Valor::Texto(parse_texto(&chars, &mut i)?)
        } else if s[i..].starts_with("true") {
            i += 4;
            Valor::Bool(true)
        } else if s[i..].starts_with("false") {
            i += 5;
            Valor::Bool(false)
        } else {
            let ini = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || "-+.eE".contains(chars[i])) {
                i += 1;
            }
            let txt: String = chars[ini..i].iter().collect();
            Valor::Numero(txt.parse().map_err(|_| format!("número inválido: {txt}"))?)
        };
        mapa.insert(chave, valor);
        pular(&mut i);
        if i < chars.len() && chars[i] == ',' {
            i += 1;
        } else if i < chars.len() && chars[i] == '}' {
            break;
        } else {
            return Err("esperado ',' ou '}'".into());
        }
    }
    Ok(mapa)
}

fn parse_texto(chars: &[char], i: &mut usize) -> Result<String, String> {
    if *i >= chars.len() || chars[*i] != '"' {
        return Err("esperada string".into());
    }
    *i += 1;
    let mut out = String::new();
    while *i < chars.len() {
        match chars[*i] {
            '"' => {
                *i += 1;
                return Ok(out);
            }
            '\\' => {
                *i += 1;
                if *i < chars.len() {
                    match chars[*i] {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'u' => {
                            let hex: String = chars[*i + 1..(*i + 5).min(chars.len())].iter().collect();
                            if let Some(c) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                                out.push(c);
                            }
                            *i += 4;
                        }
                        c => out.push(c),
                    }
                    *i += 1;
                }
            }
            c => {
                out.push(c);
                *i += 1;
            }
        }
    }
    Err("string não terminada".into())
}

pub fn escapar(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
