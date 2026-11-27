//! Leitor mínimo do formato KeyValues (VDF/ACF) da Steam: chaves e valores entre aspas e blocos `{ }`.

#[derive(Debug)]
pub enum Valor {
    Texto(String),
    Bloco(Vec<(String, Valor)>),
}

impl Valor {
    /// Primeiro filho com essa chave (a Steam não diferencia maiúsculas nas chaves).
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Bloco(itens) => itens.iter().find(|(k, _)| k.eq_ignore_ascii_case(chave)).map(|(_, v)| v),
            Valor::Texto(_) => None,
        }
    }

    pub fn texto(&self, chave: &str) -> Option<&str> {
        match self.get(chave)? {
            Valor::Texto(t) => Some(t),
            Valor::Bloco(_) => None,
        }
    }

    pub fn filhos(&self) -> &[(String, Valor)] {
        match self {
            Valor::Bloco(itens) => itens,
            Valor::Texto(_) => &[],
        }
    }
}

enum Token {
    Texto(String),
    Abre,
    Fecha,
}

fn tokens(fonte: &str) -> Vec<Token> {
    let mut saida = Vec::new();
    let mut chars = fonte.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => saida.push(Token::Abre),
            '}' => saida.push(Token::Fecha),
            '"' => {
                let mut texto = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => texto.push('\n'),
                            Some('t') => texto.push('\t'),
                            Some(outro) => texto.push(outro),
                            None => break,
                        },
                        _ => texto.push(c),
                    }
                }
                saida.push(Token::Texto(texto));
            }
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    saida
}

fn bloco(iter: &mut std::vec::IntoIter<Token>) -> Vec<(String, Valor)> {
    let mut itens = Vec::new();
    while let Some(token) = iter.next() {
        let chave = match token {
            Token::Texto(k) => k,
            Token::Fecha => break,
            Token::Abre => continue,
        };
        match iter.next() {
            Some(Token::Texto(v)) => itens.push((chave, Valor::Texto(v))),
            Some(Token::Abre) => itens.push((chave, Valor::Bloco(bloco(iter)))),
            Some(Token::Fecha) | None => break,
        }
    }
    itens
}

/// Lê o arquivo inteiro como um bloco raiz.
pub fn ler(fonte: &str) -> Valor {
    let mut iter = tokens(fonte).into_iter();
    Valor::Bloco(bloco(&mut iter))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_manifesto_e_bibliotecas() {
        let acf = ler(r#""AppState" { "appid" "108600" "name" "Jogo \"X\"" "StateFlags" "4" }"#);
        let app = acf.get("AppState").unwrap();
        assert_eq!(app.texto("appid"), Some("108600"));
        assert_eq!(app.texto("name"), Some("Jogo \"X\""));

        let libs = ler("\"libraryfolders\"\n{\n\"0\" { \"path\" \"F:\\\\SteamLibrary\" \"apps\" { \"10\" \"5\" } }\n}");
        let pastas: Vec<_> = libs.get("libraryfolders").unwrap().filhos().iter().filter_map(|(_, v)| v.texto("path")).collect();
        assert_eq!(pastas, vec!["F:\\SteamLibrary"]);
    }
}
