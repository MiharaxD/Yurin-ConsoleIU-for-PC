//! Scraper de arte pelo SteamGridDB (API v2). A chave de cada usuário fica no Gerenciador de
//! Credenciais do Windows (crate `keyring`), nunca no banco nem no código. Nas ROMs, as opções do
//! ScreenScraper (`screenscraper.rs`) vêm antes das do SteamGridDB.

use reqwest::Url;
use rusqlite::params;
use serde::Serialize;
use serde_json::Value;
use tauri::State;

use super::{arte, erro, ficha, screenscraper, Banco};

const API: &str = "https://www.steamgriddb.com/api/v2/";
const SERVICO_CREDENCIAL: &str = "app.yurin.console";
const USUARIO_CREDENCIAL: &str = "steamgriddb";

#[derive(Serialize)]
pub struct OpcaoArte {
    url: String,
    miniatura: String,
    /// 0 quando a fonte não informa.
    largura: u32,
    altura: u32,
    /// `steamgriddb` ou `screenscraper`.
    fonte: &'static str,
}

impl OpcaoArte {
    pub fn screenscraper(url: String) -> Self {
        OpcaoArte { miniatura: url.clone(), url, largura: 0, altura: 0, fonte: "screenscraper" }
    }
}

fn credencial() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICO_CREDENCIAL, USUARIO_CREDENCIAL).map_err(erro)
}

fn chave() -> Result<String, String> {
    credencial()?.get_password().map_err(|_| "sem-chave".to_string())
}

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("Yurin/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(erro)
}

async fn get(cliente: &reqwest::Client, chave: &str, url: Url) -> Result<Value, String> {
    let resposta = cliente.get(url).bearer_auth(chave).send().await.map_err(erro)?;
    match resposta.status().as_u16() {
        401 | 403 => return Err("chave-invalida".into()),
        404 => return Ok(Value::Null),
        _ => {}
    }
    resposta.error_for_status().map_err(erro)?.json::<Value>().await.map_err(erro)
}

fn endpoint(segmentos: &[&str], consulta: &[(&str, &str)]) -> Result<Url, String> {
    let mut url = Url::parse(API).map_err(erro)?;
    url.path_segments_mut().map_err(|_| "url inválida".to_string())?.pop_if_empty().extend(segmentos);
    url.query_pairs_mut().extend_pairs(consulta);
    Ok(url)
}

#[tauri::command]
pub fn steamgriddb_configurado() -> bool {
    chave().is_ok()
}

/// Valida a chave numa busca simples e guarda no Gerenciador de Credenciais. `None` apaga a chave.
#[tauri::command]
pub async fn definir_chave_steamgriddb(chave: Option<String>) -> Result<(), String> {
    let entrada = credencial()?;
    let Some(chave) = chave.map(|c| c.trim().to_string()).filter(|c| !c.is_empty()) else {
        return match entrada.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(erro(e)),
        };
    };
    get(&cliente()?, &chave, endpoint(&["search", "autocomplete", "portal"], &[])?).await?;
    entrada.set_password(&chave).map_err(erro)
}

/// Id do jogo no SteamGridDB: pelo id da loja quando ele conhece a plataforma (Steam, GOG, Ubisoft), senão
/// (ou se a loja não achar) pela busca do título. Fica em cache no banco.
async fn id_no_sgdb(banco: &Banco, cliente: &reqwest::Client, chave: &str, id: &str) -> Result<i64, String> {
    let ficha = ficha(&*banco.conn()?, id)?;
    if let Some(sgdb) = ficha.sgdb_id {
        return Ok(sgdb);
    }
    let plataforma = match ficha.loja.as_str() {
        "steam" => Some("steam"),
        "gog" => Some("gog"),
        "ubisoft" => Some("uplay"),
        _ => None,
    };
    let achado = match plataforma {
        Some(p) => get(cliente, chave, endpoint(&["games", p, &ficha.externo], &[])?)
            .await
            .ok()
            .and_then(|r| r["data"]["id"].as_i64()),
        None => None,
    };
    let achado = match achado {
        Some(a) => Some(a),
        None => get(cliente, chave, endpoint(&["search", "autocomplete", &ficha.titulo], &[])?).await?["data"][0]["id"]
            .as_i64(),
    };
    let sgdb = achado.ok_or_else(|| "jogo-nao-encontrado".to_string())?;
    banco.conn()?.execute("UPDATE jogos SET sgdb_id = ?1 WHERE id = ?2", params![sgdb, id]).map_err(erro)?;
    Ok(sgdb)
}

async fn opcoes(banco: &Banco, id: &str, tipo: &str) -> Result<Vec<OpcaoArte>, String> {
    arte::coluna(tipo)?;
    let chave = chave()?;
    let cliente = cliente()?;
    let sgdb = id_no_sgdb(banco, &cliente, &chave, id).await?.to_string();
    let (recurso, consulta): (&str, &[(&str, &str)]) = match tipo {
        // Capas em retrato (2:3), as proporções que o SteamGridDB usa para "grids" verticais.
        "capa" => ("grids", &[("dimensions", "600x900,342x482,660x930"), ("types", "static")]),
        "banner" => ("heroes", &[("types", "static")]),
        "logo" => ("logos", &[("types", "static")]),
        _ => ("icons", &[("types", "static")]),
    };
    let dados = get(&cliente, &chave, endpoint(&[recurso, "game", &sgdb], consulta)?).await?;
    let lista = dados["data"].as_array().cloned().unwrap_or_default();
    Ok(lista
        .iter()
        .filter_map(|item| {
            Some(OpcaoArte {
                url: item["url"].as_str()?.to_string(),
                miniatura: item["thumb"].as_str().or(item["url"].as_str())?.to_string(),
                largura: item["width"].as_u64().unwrap_or(0) as u32,
                altura: item["height"].as_u64().unwrap_or(0) as u32,
                fonte: "steamgriddb",
            })
        })
        .collect())
}

/// Opções de arte. Nas ROMs com ScreenScraper configurado, as dele vêm primeiro; o erro de uma fonte só
/// aparece se a outra também não trouxer nada.
#[tauri::command]
pub async fn buscar_artes(banco: State<'_, Banco>, id: String, tipo: String) -> Result<Vec<OpcaoArte>, String> {
    let rom = ficha(&*banco.conn()?, &id)?.loja == "rom";
    if !rom || !screenscraper::configurado() {
        return opcoes(&banco, &id, &tipo).await;
    }
    let ss = screenscraper::opcoes(&banco, &id, &tipo).await;
    let sgdb = if chave().is_ok() { opcoes(&banco, &id, &tipo).await } else { Ok(Vec::new()) };
    match (ss, sgdb) {
        (Ok(mut a), Ok(b)) => {
            a.extend(b);
            Ok(a)
        }
        (Ok(a), Err(_)) => Ok(a),
        (Err(e), Ok(b)) if b.is_empty() => Err(e),
        (Err(_), Ok(b)) => Ok(b),
        (Err(e), Err(_)) => Err(e),
    }
}

async fn baixar_e_salvar(banco: &Banco, id: &str, tipo: &str, url: &str) -> Result<(), String> {
    let url = Url::parse(url).map_err(erro)?;
    // Só baixa do próprio SteamGridDB (as URLs vêm das opções devolvidas por ele).
    let host = url.host_str().unwrap_or_default();
    if url.scheme() != "https" || !(host == "steamgriddb.com" || host.ends_with(".steamgriddb.com")) {
        return Err("origem de imagem não permitida".into());
    }
    let bytes = cliente()?.get(url).send().await.map_err(erro)?.error_for_status().map_err(erro)?.bytes().await.map_err(erro)?;
    arte::salvar(banco, id, tipo, &bytes)
}

#[tauri::command]
pub async fn definir_arte_url(banco: State<'_, Banco>, id: String, tipo: String, url: String) -> Result<(), String> {
    if Url::parse(&url).is_ok_and(|u| screenscraper::origem_permitida(&u)) {
        return screenscraper::baixar(&banco, &id, &tipo, &url).await;
    }
    baixar_e_salvar(&banco, &id, &tipo, &url).await
}

/// Preenche capa, fundo e logo que faltam nos jogos instalados: nas ROMs, primeiro pelo ScreenScraper;
/// depois, em todos, pela primeira opção do SteamGridDB. Devolve quantas artes foram baixadas. Sem
/// credenciais, a fonte correspondente é pulada.
#[tauri::command]
pub async fn completar_artes(banco: State<'_, Banco>) -> Result<usize, String> {
    let das_roms = screenscraper::completar(&banco).await?;
    if chave().is_err() {
        return Ok(das_roms);
    }
    let faltando: Vec<(String, Vec<&'static str>)> = {
        let conn = banco.conn()?;
        let mut consulta = conn
            .prepare("SELECT id, capa IS NULL, banner IS NULL, logo IS NULL FROM jogos WHERE instalado = 1 AND loja <> 'app'")
            .map_err(erro)?;
        consulta
            .query_map([], |r| {
                let tipos = [("capa", r.get::<_, bool>(1)?), ("banner", r.get(2)?), ("logo", r.get(3)?)]
                    .into_iter()
                    .filter_map(|(t, falta)| falta.then_some(t))
                    .collect::<Vec<_>>();
                Ok((r.get::<_, String>(0)?, tipos))
            })
            .map_err(erro)?
            .filter_map(Result::ok)
            .filter(|(_, tipos)| !tipos.is_empty())
            .collect()
    };

    let mut baixadas = das_roms;
    for (id, tipos) in faltando {
        for tipo in tipos {
            match opcoes(&banco, &id, tipo).await {
                Ok(lista) => {
                    if let Some(primeira) = lista.first() {
                        if baixar_e_salvar(&banco, &id, tipo, &primeira.url).await.is_ok() {
                            baixadas += 1;
                        }
                    }
                }
                Err(e) if e == "chave-invalida" => return Err(e),
                // Jogo não achado ou falha de rede: segue para o próximo.
                Err(_) => break,
            }
        }
    }
    Ok(baixadas)
}
