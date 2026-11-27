//! Jogos instalados do Ubisoft Connect: `HKLM\SOFTWARE\Ubisoft\Launcher\Installs\<id>` (visões 32 e 64 bits)
//! com `InstallDir`. O nome vem da chave de desinstalação `Uplay Install <id>` ou, sem ela, da pasta.

use std::path::Path;

use super::registro::{self, Programa};
use super::Encontrado;

const INSTALLS: [&str; 2] = [r"SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs", r"SOFTWARE\Ubisoft\Launcher\Installs"];

fn titulo(id: &str, pasta: &str, programas: &[Programa]) -> String {
    let chave = format!("Uplay Install {id}");
    programas
        .iter()
        .find(|p| p.chave.eq_ignore_ascii_case(&chave))
        .and_then(|p| p.nome.clone())
        .or_else(|| Path::new(pasta.trim_end_matches('\\')).file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| id.to_string())
}

fn montar(id: &str, pasta: &str, programas: &[Programa]) -> Encontrado {
    Encontrado {
        loja: "ubisoft",
        externo: id.to_string(),
        titulo: titulo(id, pasta, programas),
        pasta: Some(pasta.to_string()),
        iniciar: format!("uplay://launch/{id}/0"),
        argumentos: None,
    }
}

/// Lista os jogos instalados. `None` se o Ubisoft Connect não estiver instalado.
pub fn instalados(programas: &[Programa]) -> Option<Vec<Encontrado>> {
    let mut existe = false;
    let mut jogos: Vec<Encontrado> = Vec::new();
    for base in INSTALLS {
        let Some(ids) = registro::subchaves_maquina(base) else { continue };
        existe = true;
        for id in ids {
            if jogos.iter().any(|j| j.externo == id) {
                continue;
            }
            let Some(pasta) = registro::valor_maquina(&format!(r"{base}\{id}"), "InstallDir") else { continue };
            let pasta = pasta.replace('/', "\\");
            if Path::new(&pasta).is_dir() {
                jogos.push(montar(&id, &pasta, programas));
            }
        }
    }
    existe.then_some(jogos)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_pela_desinstalacao_ou_pasta() {
        let programas = [Programa { chave: "Uplay Install 437".into(), nome: Some("Far Cry 5".into()), ..Default::default() }];
        let jogo = montar("437", r"D:\Ubisoft\FC5\", &programas);
        assert_eq!(jogo.titulo, "Far Cry 5");
        assert_eq!(jogo.iniciar, "uplay://launch/437/0");
        assert_eq!(montar("9", r"D:\Ubisoft\Rayman Legends\", &[]).titulo, "Rayman Legends");
    }
}
