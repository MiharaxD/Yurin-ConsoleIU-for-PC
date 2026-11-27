//! Jogos instalados do GOG, com ou sem o Galaxy: chaves de desinstalação `<id>_is1` da GOG.com e o
//! `goggame-<id>.info` na pasta do jogo, cuja tarefa principal diz o executável. O jogo abre direto por ele.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::registro::Programa;
use super::Encontrado;

fn id_do_programa(p: &Programa) -> Option<&str> {
    let id = p.chave.strip_suffix("_is1")?;
    let numerico = !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit());
    (numerico && p.editora.as_deref() == Some("GOG.com")).then_some(id)
}

/// Executável (absoluto) e argumentos da tarefa principal. `None` em DLC (sem tarefa ou de outro jogo) e
/// quando a tarefa não é um arquivo.
fn tarefa(info: &Value, id: &str, pasta: &Path) -> Option<(String, Option<String>)> {
    if info["rootGameId"].as_str().is_some_and(|raiz| raiz != id) {
        return None;
    }
    let tarefas = info["playTasks"].as_array()?;
    let principal = tarefas.iter().find(|t| t["isPrimary"].as_bool() == Some(true)).or(tarefas.first())?;
    if principal["type"].as_str() != Some("FileTask") {
        return None;
    }
    let exe = pasta.join(principal["path"].as_str()?.replace('/', "\\"));
    let argumentos = principal["arguments"].as_str().map(str::trim).filter(|a| !a.is_empty()).map(str::to_string);
    Some((exe.to_string_lossy().into_owned(), argumentos))
}

fn ler(p: &Programa) -> Option<Encontrado> {
    let id = id_do_programa(p)?;
    let pasta = Path::new(p.pasta.as_deref()?);
    let info: Value = serde_json::from_str(&fs::read_to_string(pasta.join(format!("goggame-{id}.info"))).ok()?).ok()?;
    let (iniciar, argumentos) = tarefa(&info, id, pasta)?;
    let titulo = info["name"].as_str().or(p.nome.as_deref()).unwrap_or(id).trim().to_string();
    Some(Encontrado {
        loja: "gog",
        externo: id.to_string(),
        titulo,
        pasta: Some(pasta.to_string_lossy().into_owned()),
        iniciar,
        argumentos,
    })
}

/// Lista os jogos instalados. `None` se não houver nenhum jogo do GOG no PC.
pub fn instalados(programas: &[Programa]) -> Option<Vec<Encontrado>> {
    let jogos: Vec<_> = programas.iter().filter_map(ler).collect();
    (!jogos.is_empty()).then_some(jogos)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tarefa_principal_e_dlc() {
        let pasta = Path::new(r"D:\GOG\Jogo");
        let info = serde_json::json!({ "gameId": "1", "rootGameId": "1", "name": "Jogo", "playTasks": [
            { "type": "FileTask", "path": "extra.exe" },
            { "isPrimary": true, "type": "FileTask", "path": "bin/jogo.exe", "arguments": " -windowed " }
        ]});
        let (exe, args) = tarefa(&info, "1", pasta).unwrap();
        assert_eq!(exe, r"D:\GOG\Jogo\bin\jogo.exe");
        assert_eq!(args.as_deref(), Some("-windowed"));

        let dlc = serde_json::json!({ "gameId": "2", "rootGameId": "1", "playTasks": [] });
        assert!(tarefa(&dlc, "2", pasta).is_none());

        let gog = Programa { chave: "1207658924_is1".into(), editora: Some("GOG.com".into()), ..Default::default() };
        assert_eq!(id_do_programa(&gog), Some("1207658924"));
        let outro = Programa { chave: "7-Zip_is1".into(), editora: Some("GOG.com".into()), ..Default::default() };
        assert!(id_do_programa(&outro).is_none());
    }
}
