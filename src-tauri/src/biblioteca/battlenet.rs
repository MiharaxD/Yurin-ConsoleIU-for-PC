//! Jogos instalados do Battle.net: chaves de desinstalação cujo `UninstallString` traz `--uid=<id interno>`,
//! cruzadas com a lista de produtos conhecidos. Abre pelo cliente: `Battle.net.exe --exec="launch <produto>"`.

use std::path::{Path, PathBuf};

use super::registro::Programa;
use super::Encontrado;

/// (código do produto para `--exec`, id interno do `--uid`). Os códigos diferenciam maiúsculas.
const PRODUTOS: &[(&str, &str)] = &[
    ("WoW", "wow"),
    ("D3", "diablo3"),
    ("S2", "s2"),
    ("S1", "s1"),
    ("WTCG", "hs_beta"),
    ("Hero", "heroes"),
    ("Pro", "prometheus"),
    ("OSI", "osi"),
    ("Fen", "Fen"),
    ("ANBS", "anbs"),
    ("D1", "D1"),
    ("W3", "w3"),
    ("W1R", "w1r"),
    ("W2R", "w2r"),
    ("W1", "w1"),
    ("W2", "w2"),
    ("GRY", "gryphon"),
    ("RTRO", "rtro"),
    ("WLBY", "wlby"),
    ("VIPR", "viper"),
    ("ODIN", "odin"),
    ("LAZR", "lazarus"),
    ("ZEUS", "zeus"),
    ("FORE", "fore"),
    ("AUKS", "auks"),
    ("PNTA", "pinta"),
    ("ARIS", "aris"),
    ("SCOR", "scorpio"),
    ("ARK", "arkansas"),
    ("LBRA", "libra"),
    ("AQUA", "aqua"),
];

fn uid(desinstalar: &str) -> Option<&str> {
    let inicio = desinstalar.find("--uid=")? + "--uid=".len();
    let resto = &desinstalar[inicio..];
    let fim = resto.find(|c: char| c.is_whitespace() || c == '"').unwrap_or(resto.len());
    Some(&resto[..fim]).filter(|u| !u.is_empty())
}

fn produto(p: &Programa) -> Option<&'static str> {
    let uid = uid(p.desinstalar.as_deref()?)?;
    PRODUTOS.iter().find(|(_, interno)| uid.eq_ignore_ascii_case(interno)).map(|(codigo, _)| *codigo)
}

/// Executável do cliente: pela chave de desinstalação "Battle.net" ou no lugar padrão.
fn cliente(programas: &[Programa]) -> Option<PathBuf> {
    let pela_chave = programas
        .iter()
        .find(|p| p.chave.eq_ignore_ascii_case("Battle.net"))
        .and_then(|p| p.pasta.as_deref())
        .map(|pasta| Path::new(pasta).join("Battle.net.exe"));
    let padrao = std::env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join(r"Battle.net\Battle.net.exe"));
    pela_chave.into_iter().chain(padrao).find(|exe| exe.is_file())
}

fn ler(p: &Programa, exe: &str) -> Option<Encontrado> {
    let codigo = produto(p)?;
    let nome = p.nome.as_deref()?;
    if nome.ends_with("Test") || nome.ends_with("Beta") {
        return None;
    }
    let pasta = p.pasta.as_deref().filter(|pasta| Path::new(pasta).is_dir())?;
    Some(Encontrado {
        loja: "battlenet",
        externo: codigo.to_string(),
        titulo: nome.to_string(),
        pasta: Some(pasta.to_string()),
        iniciar: exe.to_string(),
        argumentos: Some(format!("--exec=\"launch {codigo}\"")),
    })
}

/// Lista os jogos instalados. `None` se o cliente do Battle.net não estiver instalado.
pub fn instalados(programas: &[Programa]) -> Option<Vec<Encontrado>> {
    let exe = cliente(programas)?.to_string_lossy().into_owned();
    let mut jogos: Vec<Encontrado> = Vec::new();
    for jogo in programas.iter().filter_map(|p| ler(p, &exe)) {
        if !jogos.iter().any(|j| j.externo == jogo.externo) {
            jogos.push(jogo);
        }
    }
    Some(jogos)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn produto_pelo_uid() {
        let wow = Programa {
            chave: "World of Warcraft".into(),
            nome: Some("World of Warcraft".into()),
            desinstalar: Some(r#""C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe" --lang=ptBR --uid=wow --displayname="World of Warcraft""#.into()),
            ..Default::default()
        };
        assert_eq!(produto(&wow), Some("WoW"));
        let hs = Programa { desinstalar: Some("x.exe --uid=hs_beta --lang=ptBR".into()), ..Default::default() };
        assert_eq!(produto(&hs), Some("WTCG"));
        let outro = Programa { desinstalar: Some("x.exe --uid=desconhecido".into()), ..Default::default() };
        assert!(produto(&outro).is_none());
    }
}
