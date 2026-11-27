//! Jogos instalados da Epic: um manifesto JSON (`*.item`) por jogo em `%ProgramData%\Epic\EpicGamesLauncher\Data\Manifests`.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use super::Encontrado;

fn pasta_manifestos() -> Option<PathBuf> {
    let base = std::env::var_os("ProgramData")?;
    let pasta = PathBuf::from(base).join(r"Epic\EpicGamesLauncher\Data\Manifests");
    pasta.is_dir().then_some(pasta)
}

fn ler_manifesto(item: &Value) -> Option<Encontrado> {
    let texto = |chave: &str| item.get(chave).and_then(Value::as_str).filter(|s| !s.is_empty());

    let incompleto = item.get("bIsIncompleteInstall").and_then(Value::as_bool).unwrap_or(false);
    let jogo = item
        .get("AppCategories")
        .and_then(Value::as_array)
        .is_some_and(|cats| cats.iter().any(|c| c.as_str() == Some("games")));
    let app = texto("AppName")?;
    // DLCs têm um MainGameAppName diferente do próprio AppName.
    let dlc = texto("MainGameAppName").is_some_and(|principal| principal != app);
    if incompleto || !jogo || dlc || texto("LaunchExecutable").is_none() {
        return None;
    }

    let namespace = texto("CatalogNamespace")?;
    let item_id = texto("CatalogItemId")?;
    Some(Encontrado {
        loja: "epic",
        externo: app.to_string(),
        titulo: texto("DisplayName").unwrap_or(app).trim().to_string(),
        pasta: texto("InstallLocation").map(str::to_string),
        iniciar: format!("com.epicgames.launcher://apps/{namespace}%3A{item_id}%3A{app}?action=launch&silent=true"),
        argumentos: None,
    })
}

/// Lista os jogos instalados. `None` se a Epic não estiver instalada.
pub fn instalados() -> Option<Vec<Encontrado>> {
    let pasta = pasta_manifestos()?;
    let mut jogos = Vec::new();
    for entrada in fs::read_dir(pasta).ok()?.flatten() {
        let caminho = entrada.path();
        if caminho.extension().is_some_and(|e| e.eq_ignore_ascii_case("item")) {
            let Ok(fonte) = fs::read_to_string(&caminho) else { continue };
            let Ok(item) = serde_json::from_str::<Value>(&fonte) else { continue };
            if let Some(jogo) = ler_manifesto(&item) {
                jogos.push(jogo);
            }
        }
    }
    Some(jogos)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn filtra_e_monta_url() {
        let jogo: Value = serde_json::json!({
            "DisplayName": "Jogo", "AppName": "App1", "MainGameAppName": "App1",
            "CatalogNamespace": "ns", "CatalogItemId": "item", "LaunchExecutable": "jogo.exe",
            "InstallLocation": "D:\\Jogos\\Jogo", "bIsIncompleteInstall": false, "AppCategories": ["public", "games"]
        });
        let achado = ler_manifesto(&jogo).unwrap();
        assert_eq!(achado.iniciar, "com.epicgames.launcher://apps/ns%3Aitem%3AApp1?action=launch&silent=true");

        let plugin = serde_json::json!({ "AppName": "P", "CatalogNamespace": "ns", "CatalogItemId": "i",
            "LaunchExecutable": "x", "AppCategories": ["plugins"] });
        assert!(ler_manifesto(&plugin).is_none());
    }
}
