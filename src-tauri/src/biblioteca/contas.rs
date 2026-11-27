//! Biblioteca das contas: jogos possuídos, inclusive os não instalados.
//! - Steam: Web API oficial (`IPlayerService/GetOwnedGames`) com a chave do próprio usuário, guardada no
//!   Gerenciador de Credenciais; a conta é a deste PC (`steam::steamid64`). Traz também o tempo jogado.
//! - GOG: banco local do Galaxy 2.0 (`galaxy-2.0.db`), lido numa cópia só-leitura (o Galaxy pode estar
//!   com ele aberto). O esquema não é documentado: se mudar, a GOG só fica de fora.
//! - Epic, EA, Ubisoft e Battle.net não têm fonte viável sem login com segredo no código.
//!
//! Jogos da conta entram como não instalados e nunca sobrescrevem o que os importadores locais gravam.

use std::collections::BTreeMap;
use std::path::PathBuf;

use reqwest::Url;
use rusqlite::{params, Connection, OpenFlags};
use serde::Serialize;
use serde_json::Value;
use tauri::State;

use super::{agora, aplicar_tempos_steam, erro, steam, Banco, Encontrado};

const SERVICO_CREDENCIAL: &str = "app.yurin.console";
const USUARIO_STEAM: &str = "steam";

fn credencial_steam() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICO_CREDENCIAL, USUARIO_STEAM).map_err(erro)
}

fn chave_steam() -> Option<String> {
    credencial_steam().ok()?.get_password().ok()
}

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("Yurin/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(erro)
}

/// Jogos da conta Steam com o tempo jogado. Lista vazia vem de perfil com "detalhes de jogos" privados.
async fn possuidos_steam(chave: &str) -> Result<(Vec<Encontrado>, Vec<steam::Tempo>), String> {
    let steamid = steam::steamid64().ok_or("sem-conta-steam")?;
    let url = Url::parse_with_params(
        "https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/",
        &[
            ("key", chave),
            ("steamid", steamid.as_str()),
            ("include_appinfo", "1"),
            ("include_played_free_games", "1"),
            ("format", "json"),
        ],
    )
    .map_err(erro)?;
    let resposta = cliente()?.get(url).send().await.map_err(|e| erro(e.without_url()))?;
    match resposta.status().as_u16() {
        401 | 403 => return Err("chave-steam-invalida".into()),
        429 => return Err("steam-indisponivel".into()),
        _ => {}
    }
    let corpo: Value =
        resposta.error_for_status().map_err(|e| erro(e.without_url()))?.json().await.map_err(|e| erro(e.without_url()))?;
    let Some(jogos) = corpo["response"]["games"].as_array() else {
        return Err("steam-perfil-privado".into());
    };
    Ok(ler_steam(jogos))
}

fn ler_steam(jogos: &[Value]) -> (Vec<Encontrado>, Vec<steam::Tempo>) {
    let mut achados = Vec::new();
    let mut tempos = Vec::new();
    for jogo in jogos {
        let (Some(appid), Some(nome)) = (jogo["appid"].as_u64(), jogo["name"].as_str()) else { continue };
        let appid = appid.to_string();
        let minutos = jogo["playtime_forever"].as_i64().unwrap_or(0);
        let ultima = jogo["rtime_last_played"].as_i64().filter(|&t| t > 0);
        if minutos > 0 || ultima.is_some() {
            tempos.push(steam::Tempo { appid: appid.clone(), segundos: minutos * 60, ultima });
        }
        achados.push(Encontrado {
            loja: "steam",
            iniciar: format!("steam://rungameid/{appid}"),
            externo: appid,
            titulo: nome.trim().to_string(),
            pasta: None,
            argumentos: None,
        });
    }
    (achados, tempos)
}

fn banco_galaxy() -> Option<PathBuf> {
    let caminho = PathBuf::from(std::env::var_os("ProgramData")?).join(r"GOG.com\Galaxy\storage\galaxy-2.0.db");
    caminho.is_file().then_some(caminho)
}

const SQL_GOG: &str = "SELECT substr(r.releaseKey, 5) AS id, MIN(d.title)
     FROM LibraryReleases r JOIN LimitedDetails d ON CAST(d.productId AS TEXT) = substr(r.releaseKey, 5)
     WHERE r.releaseKey LIKE 'gog\\_%' ESCAPE '\\' AND d.title IS NOT NULL AND d.title <> ''
     GROUP BY id";

fn ler_gog(conn: &Connection) -> rusqlite::Result<Vec<Encontrado>> {
    let mut consulta = conn.prepare(SQL_GOG)?;
    let linhas = consulta.query_map([], |r| {
        let id: String = r.get(0)?;
        Ok(Encontrado {
            loja: "gog",
            iniciar: format!("goggalaxy://openGameView/gog_{id}"),
            externo: id,
            titulo: r.get::<_, String>(1)?.trim().to_string(),
            pasta: None,
            argumentos: None,
        })
    })?;
    linhas.collect()
}

/// Jogos da conta GOG pelo Galaxy. `None` sem Galaxy ou se o esquema do banco não for o esperado.
fn possuidos_gog() -> Option<Vec<Encontrado>> {
    let original = banco_galaxy()?;
    let pasta = std::env::temp_dir().join("yurin-galaxy");
    std::fs::create_dir_all(&pasta).ok()?;
    let copia = pasta.join("galaxy-2.0.db");
    // O WAL tem as mudanças ainda não passadas ao arquivo principal; sem ele a cópia pode vir antiga.
    for sufixo in ["", "-wal", "-shm"] {
        let de = PathBuf::from(format!("{}{sufixo}", original.display()));
        let para = PathBuf::from(format!("{}{sufixo}", copia.display()));
        let _ = std::fs::remove_file(&para);
        if de.is_file() && std::fs::copy(&de, &para).is_err() && sufixo.is_empty() {
            return None;
        }
    }
    let resultado = Connection::open_with_flags(&copia, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .and_then(|conn| ler_gog(&conn))
        .inspect_err(|e| eprintln!("GOG Galaxy: {e}"))
        .ok();
    let _ = std::fs::remove_dir_all(&pasta);
    resultado
}

/// Grava os jogos da conta que ainda não estão no banco, como não instalados. Devolve quantos entraram.
fn gravar_conta(conn: &mut Connection, achados: &[Encontrado]) -> rusqlite::Result<usize> {
    let tx = conn.transaction()?;
    let mut novos = 0;
    {
        let mut inserir = tx.prepare(
            "INSERT INTO jogos (id, loja, externo, titulo, iniciar, instalado, adicionado_em)
             VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)
             ON CONFLICT(id) DO NOTHING",
        )?;
        let quando = agora();
        for j in achados {
            novos += inserir.execute(params![format!("{}:{}", j.loja, j.externo), j.loja, j.externo, j.titulo, j.iniciar, quando])?;
        }
    }
    tx.commit()?;
    Ok(novos)
}

#[derive(Serialize)]
pub struct ResumoContas {
    /// Jogos possuídos por loja; `None` quando a conta não está configurada ou não foi achada.
    lojas: BTreeMap<&'static str, Option<usize>>,
}

/// Traz a biblioteca das contas (Steam e GOG). A GOG é gravada antes; um erro da Steam vem depois.
#[tauri::command]
pub async fn importar_contas(banco: State<'_, Banco>) -> Result<ResumoContas, String> {
    let gog = tauri::async_runtime::spawn_blocking(possuidos_gog).await.map_err(erro)?;
    let mut lojas = BTreeMap::new();
    if let Some(jogos) = &gog {
        gravar_conta(&mut *banco.conn()?, jogos).map_err(erro)?;
    }
    lojas.insert("gog", gog.map(|j| j.len()));

    let Some(chave) = chave_steam() else {
        lojas.insert("steam", None);
        return Ok(ResumoContas { lojas });
    };
    let (jogos, tempos) = possuidos_steam(&chave).await?;
    let mut conn = banco.conn()?;
    gravar_conta(&mut conn, &jogos).map_err(erro)?;
    aplicar_tempos_steam(&mut conn, &tempos).map_err(erro)?;
    lojas.insert("steam", Some(jogos.len()));
    Ok(ResumoContas { lojas })
}

#[tauri::command]
pub fn steam_configurado() -> bool {
    chave_steam().is_some()
}

/// Valida a chave da Web API buscando os jogos da conta deste PC e guarda no Gerenciador de Credenciais.
/// `None` apaga a chave.
#[tauri::command]
pub async fn definir_chave_steam(chave: Option<String>) -> Result<(), String> {
    let entrada = credencial_steam()?;
    let Some(chave) = chave.map(|c| c.trim().to_string()).filter(|c| !c.is_empty()) else {
        return match entrada.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(erro(e)),
        };
    };
    match possuidos_steam(&chave).await {
        Ok(_) => {}
        // Perfil privado não invalida a chave: ela é guardada e o aviso aparece ao importar.
        Err(e) if e == "steam-perfil-privado" => {}
        Err(e) => return Err(e),
    }
    entrada.set_password(&chave).map_err(erro)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn steam_com_tempo() {
        let jogos = serde_json::json!([
            { "appid": 10, "name": " Counter-Strike ", "playtime_forever": 3, "rtime_last_played": 1700000000 },
            { "appid": 20, "name": "Nunca jogado", "playtime_forever": 0, "rtime_last_played": 0 },
            { "name": "Sem appid" }
        ]);
        let (achados, tempos) = ler_steam(jogos.as_array().unwrap());
        assert_eq!(achados.len(), 2);
        assert_eq!((achados[0].externo.as_str(), achados[0].titulo.as_str()), ("10", "Counter-Strike"));
        assert_eq!(tempos.len(), 1);
        assert_eq!((tempos[0].segundos, tempos[0].ultima), (180, Some(1700000000)));
    }

    #[test]
    fn gog_pelo_galaxy() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE LibraryReleases (releaseKey TEXT);
             CREATE TABLE LimitedDetails (productId INTEGER, title TEXT);
             INSERT INTO LibraryReleases VALUES ('gog_1207658924'), ('steam_10'), ('gog_99');
             INSERT INTO LimitedDetails VALUES (1207658924, 'Jogo GOG'), (1207658924, 'Jogo GOG'), (10, 'Da Steam');",
        )
        .unwrap();
        let jogos = ler_gog(&conn).unwrap();
        assert_eq!(jogos.len(), 1);
        assert_eq!(jogos[0].externo, "1207658924");
        assert_eq!(jogos[0].iniciar, "goggalaxy://openGameView/gog_1207658924");
    }

    #[test]
    fn conta_nao_sobrescreve_instalado() {
        let mut conn = Connection::open_in_memory().unwrap();
        super::super::migrar(&conn).unwrap();
        let instalado = Encontrado {
            loja: "steam",
            externo: "10".into(),
            titulo: "Instalado".into(),
            pasta: Some("C:\\x".into()),
            iniciar: "steam://rungameid/10".into(),
            argumentos: None,
        };
        super::super::gravar(&mut conn, "steam", None, &[instalado]).unwrap();
        let (achados, _) = ler_steam(serde_json::json!([{ "appid": 10, "name": "Outro" }, { "appid": 20, "name": "Novo" }]).as_array().unwrap());
        assert_eq!(gravar_conta(&mut conn, &achados).unwrap(), 1);
        let (titulo, instalado): (String, bool) =
            conn.query_row("SELECT titulo, instalado FROM jogos WHERE id = 'steam:10'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((titulo.as_str(), instalado), ("Instalado", true));
    }
}
