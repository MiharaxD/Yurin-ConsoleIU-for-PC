//! Metadados pelo IGDB (API v4): descrição, gêneros, data de lançamento, nota, desenvolvedora e publicadora.
//! O acesso usa um app da Twitch do próprio usuário (Client ID e Client Secret), guardado no Gerenciador
//! de Credenciais; o token de acesso fica só na memória. O jogo é achado pelo id da loja
//! (`external_games`) quando possível, senão pela busca do título. As descrições vêm em inglês.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use reqwest::Url;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

use super::{erro, Banco};

const TOKEN: &str = "https://id.twitch.tv/oauth2/token";
const API: &str = "https://api.igdb.com/v4/";
const SERVICO_CREDENCIAL: &str = "app.yurin.console";
const USUARIO_CREDENCIAL: &str = "igdb";
/// O IGDB aceita 4 requisições por segundo; as chamadas aqui são sempre em sequência.
const INTERVALO: Duration = Duration::from_millis(260);
/// Itens por consulta em lote (o IGDB devolve até 500 por página).
const LOTE: usize = 200;
const CAMPOS: &str = "fields name,summary,first_release_date,genres.name,total_rating,\
    involved_companies.company.name,involved_companies.developer,involved_companies.publisher;";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Credenciais {
    client_id: String,
    client_secret: String,
}

struct Sessao {
    client_id: String,
    token: String,
    expira: Instant,
    /// Ids de `external_game_sources` por loja do Yurin, resolvidos pelo nome na primeira consulta.
    fontes: Option<HashMap<&'static str, i64>>,
    ultima: Option<Instant>,
}

static SESSAO: Mutex<Option<Sessao>> = Mutex::new(None);

fn credencial() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICO_CREDENCIAL, USUARIO_CREDENCIAL).map_err(erro)
}

fn credenciais() -> Result<Credenciais, String> {
    let texto = credencial()?.get_password().map_err(|_| "sem-igdb".to_string())?;
    serde_json::from_str(&texto).map_err(|_| "sem-igdb".to_string())
}

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("Yurin/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(erro)
}

fn indisponivel(_: reqwest::Error) -> String {
    "igdb-indisponivel".into()
}

/// Pede um token novo à Twitch. Credenciais recusadas viram `igdb-invalido`.
async fn pedir_token(cliente: &reqwest::Client, c: &Credenciais) -> Result<(String, Instant), String> {
    let url = Url::parse_with_params(
        TOKEN,
        [("client_id", c.client_id.as_str()), ("client_secret", c.client_secret.as_str()), ("grant_type", "client_credentials")],
    )
    .map_err(erro)?;
    let resposta = cliente
        .post(url)
        .send()
        .await
        .map_err(|e| indisponivel(e.without_url()))?;
    if resposta.status().is_client_error() {
        return Err("igdb-invalido".into());
    }
    let corpo: Value = resposta.error_for_status().map_err(indisponivel)?.json().await.map_err(indisponivel)?;
    let token = corpo["access_token"].as_str().ok_or("igdb-invalido")?.to_string();
    // Renova um pouco antes de vencer.
    let validade = corpo["expires_in"].as_u64().unwrap_or(3600).saturating_sub(300);
    Ok((token, Instant::now() + Duration::from_secs(validade)))
}

/// Client ID e token válidos, pedindo um novo se não houver ou se venceu.
async fn acesso(cliente: &reqwest::Client) -> Result<(String, String), String> {
    if let Some(s) = SESSAO.lock().map_err(erro)?.as_ref().filter(|s| s.expira > Instant::now()) {
        return Ok((s.client_id.clone(), s.token.clone()));
    }
    let c = credenciais()?;
    let (token, expira) = pedir_token(cliente, &c).await?;
    *SESSAO.lock().map_err(erro)? =
        Some(Sessao { client_id: c.client_id.clone(), token: token.clone(), expira, fontes: None, ultima: None });
    Ok((c.client_id, token))
}

/// Uma consulta Apicalypse, respeitando o intervalo entre chamadas. 401 apaga o token (o próximo uso pede outro).
async fn consultar(cliente: &reqwest::Client, endpoint: &str, corpo: String) -> Result<Vec<Value>, String> {
    let espera = SESSAO.lock().map_err(erro)?.as_ref().and_then(|s| s.ultima).map(|u| INTERVALO.saturating_sub(u.elapsed()));
    if let Some(espera) = espera.filter(|e| !e.is_zero()) {
        tokio::time::sleep(espera).await;
    }
    let (client_id, token) = acesso(cliente).await?;
    let resposta = cliente
        .post(format!("{API}{endpoint}"))
        .header("Client-ID", client_id)
        .bearer_auth(token)
        .body(corpo)
        .send()
        .await
        .map_err(indisponivel);
    if let Some(s) = SESSAO.lock().map_err(erro)?.as_mut() {
        s.ultima = Some(Instant::now());
    }
    let resposta = resposta?;
    match resposta.status().as_u16() {
        401 | 403 => {
            *SESSAO.lock().map_err(erro)? = None;
            return Err("igdb-invalido".into());
        }
        429 => return Err("igdb-indisponivel".into()),
        _ => {}
    }
    let valor: Value = resposta.error_for_status().map_err(indisponivel)?.json().await.map_err(indisponivel)?;
    Ok(valor.as_array().cloned().unwrap_or_default())
}

/// Texto entre aspas para Apicalypse.
fn aspas(texto: &str) -> String {
    format!("\"{}\"", texto.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Loja do Yurin pelo nome da fonte no IGDB.
fn loja_da_fonte(nome: &str) -> Option<&'static str> {
    let nome = nome.to_lowercase();
    if nome == "steam" {
        Some("steam")
    } else if nome == "gog" || nome == "gog.com" {
        Some("gog")
    } else if nome.starts_with("epic") {
        Some("epic")
    } else if nome.contains("ubisoft") || nome.contains("uplay") {
        Some("ubisoft")
    } else {
        None
    }
}

async fn fontes(cliente: &reqwest::Client) -> Result<HashMap<&'static str, i64>, String> {
    if let Some(f) = SESSAO.lock().map_err(erro)?.as_ref().and_then(|s| s.fontes.clone()) {
        return Ok(f);
    }
    let lista = consultar(cliente, "external_game_sources", "fields id,name; limit 500;".into()).await?;
    let mapa: HashMap<&'static str, i64> = lista
        .iter()
        .filter_map(|f| Some((loja_da_fonte(f["name"].as_str()?)?, f["id"].as_i64()?)))
        .collect();
    if let Some(s) = SESSAO.lock().map_err(erro)?.as_mut() {
        s.fontes = Some(mapa.clone());
    }
    Ok(mapa)
}

/// Ids do IGDB pelos ids da loja (`externo` → jogo do IGDB).
async fn pela_loja(cliente: &reqwest::Client, loja: &str, externos: &[String]) -> Result<HashMap<String, i64>, String> {
    let Some(&fonte) = fontes(cliente).await?.get(loja) else {
        return Ok(HashMap::new());
    };
    let mut achados = HashMap::new();
    for parte in externos.chunks(LOTE) {
        let uids = parte.iter().map(|u| aspas(u)).collect::<Vec<_>>().join(",");
        let corpo = format!("fields game,uid; where external_game_source = {fonte} & uid = ({uids}); limit 500;");
        for item in consultar(cliente, "external_games", corpo).await? {
            if let (Some(uid), Some(jogo)) = (item["uid"].as_str(), item["game"].as_i64()) {
                achados.entry(uid.to_string()).or_insert(jogo);
            }
        }
    }
    Ok(achados)
}

/// Título sem as marcas entre parênteses ou colchetes que nomes de ROM costumam ter ("(USA)", "[!]").
fn limpar_titulo(titulo: &str) -> String {
    let mut limpo = String::with_capacity(titulo.len());
    let mut nivel = 0u32;
    for c in titulo.chars() {
        match c {
            '(' | '[' => nivel += 1,
            ')' | ']' => nivel = nivel.saturating_sub(1),
            _ if nivel == 0 => limpo.push(c),
            _ => {}
        }
    }
    limpo.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalizar(texto: &str) -> String {
    texto.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Id do IGDB pela busca do título, sem DLC nem versões; prefere o nome idêntico ao primeiro resultado.
async fn pelo_titulo(cliente: &reqwest::Client, titulo: &str) -> Result<Option<i64>, String> {
    let busca = limpar_titulo(titulo);
    if busca.is_empty() {
        return Ok(None);
    }
    let corpo = format!("search {}; fields id,name; where parent_game = null & version_parent = null; limit 10;", aspas(&busca));
    let lista = consultar(cliente, "games", corpo).await?;
    let alvo = normalizar(&busca);
    let identico = lista.iter().find(|j| j["name"].as_str().is_some_and(|n| normalizar(n) == alvo));
    Ok(identico.or(lista.first()).and_then(|j| j["id"].as_i64()))
}

#[derive(Default, Debug, PartialEq)]
struct Metadados {
    descricao: Option<String>,
    generos: Option<String>,
    lancamento: Option<i64>,
    nota: Option<i64>,
    desenvolvedora: Option<String>,
    publicadora: Option<String>,
}

fn empresas(jogo: &Value, papel: &str) -> Option<String> {
    let nomes: Vec<&str> = jogo["involved_companies"]
        .as_array()?
        .iter()
        .filter(|e| e[papel].as_bool() == Some(true))
        .filter_map(|e| e["company"]["name"].as_str())
        .collect();
    (!nomes.is_empty()).then(|| nomes.join(", "))
}

fn ler_metadados(jogo: &Value) -> Metadados {
    let generos: Vec<&str> = jogo["genres"].as_array().map(|g| g.iter().filter_map(|g| g["name"].as_str()).collect()).unwrap_or_default();
    Metadados {
        descricao: jogo["summary"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from),
        generos: (!generos.is_empty()).then(|| generos.join("|")),
        lancamento: jogo["first_release_date"].as_i64(),
        nota: jogo["total_rating"].as_f64().map(|n| n.round().clamp(0.0, 100.0) as i64),
        desenvolvedora: empresas(jogo, "developer"),
        publicadora: empresas(jogo, "publisher"),
    }
}

async fn detalhes(cliente: &reqwest::Client, ids: &[i64]) -> Result<HashMap<i64, Metadados>, String> {
    let mut mapa = HashMap::new();
    for parte in ids.chunks(LOTE) {
        let lista = parte.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        for jogo in consultar(cliente, "games", format!("{CAMPOS} where id = ({lista}); limit 500;")).await? {
            if let Some(id) = jogo["id"].as_i64() {
                mapa.insert(id, ler_metadados(&jogo));
            }
        }
    }
    Ok(mapa)
}

fn gravar(banco: &Banco, id: &str, igdb: i64, m: &Metadados) -> Result<(), String> {
    banco
        .conn()?
        .execute(
            "UPDATE jogos SET igdb_id = ?1, descricao = ?2, generos = ?3, lancamento = ?4, nota = ?5,
                desenvolvedora = ?6, publicadora = ?7 WHERE id = ?8",
            params![igdb, m.descricao, m.generos, m.lancamento, m.nota, m.desenvolvedora, m.publicadora, id],
        )
        .map_err(erro)?;
    Ok(())
}

fn marcar_nao_encontrado(banco: &Banco, id: &str) -> Result<(), String> {
    banco.conn()?.execute("UPDATE jogos SET igdb_id = -1 WHERE id = ?1", params![id]).map_err(erro)?;
    Ok(())
}

struct Pendente {
    id: String,
    loja: String,
    externo: String,
    titulo: String,
}

/// Acha os jogos no IGDB (loja primeiro, título depois) e grava os metadados. Devolve quantos foram preenchidos.
/// Falha de rede na busca de um título só deixa aquele jogo para a próxima vez.
async fn preencher(banco: &Banco, pendentes: Vec<Pendente>) -> Result<usize, String> {
    let cliente = cliente()?;
    let mut achados: HashMap<String, i64> = HashMap::new();

    let mut por_loja: HashMap<&str, Vec<String>> = HashMap::new();
    for p in &pendentes {
        if matches!(p.loja.as_str(), "steam" | "gog" | "epic" | "ubisoft") {
            por_loja.entry(p.loja.as_str()).or_default().push(p.externo.clone());
        }
    }
    for (loja, externos) in por_loja {
        for (externo, igdb) in pela_loja(&cliente, loja, &externos).await? {
            achados.insert(format!("{loja}:{externo}"), igdb);
        }
    }

    let sem_loja: Vec<&Pendente> = pendentes.iter().filter(|p| !achados.contains_key(&p.id)).collect();
    for p in sem_loja {
        match pelo_titulo(&cliente, &p.titulo).await {
            Ok(Some(igdb)) => {
                achados.insert(p.id.clone(), igdb);
            }
            Ok(None) => marcar_nao_encontrado(banco, &p.id)?,
            Err(e) if e == "igdb-invalido" => return Err(e),
            Err(_) => {}
        }
    }

    let mut ids: Vec<i64> = achados.values().copied().collect();
    ids.sort_unstable();
    ids.dedup();
    let dados = detalhes(&cliente, &ids).await?;
    let mut preenchidos = 0;
    for (id, igdb) in achados {
        match dados.get(&igdb) {
            Some(m) => {
                gravar(banco, &id, igdb, m)?;
                preenchidos += 1;
            }
            None => marcar_nao_encontrado(banco, &id)?,
        }
    }
    Ok(preenchidos)
}

#[tauri::command]
pub fn igdb_configurado() -> bool {
    credenciais().is_ok()
}

/// Confere as credenciais pedindo um token à Twitch e as guarda no Gerenciador de Credenciais. `None` apaga.
#[tauri::command]
pub async fn definir_credenciais_igdb(credenciais: Option<Credenciais>) -> Result<(), String> {
    let entrada = credencial()?;
    *SESSAO.lock().map_err(erro)? = None;
    let limpas = credenciais
        .map(|c| Credenciais { client_id: c.client_id.trim().to_string(), client_secret: c.client_secret.trim().to_string() })
        .filter(|c| !c.client_id.is_empty() && !c.client_secret.is_empty());
    let Some(c) = limpas else {
        return match entrada.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(erro(e)),
        };
    };
    let (token, expira) = pedir_token(&cliente()?, &c).await?;
    entrada.set_password(&serde_json::to_string(&c).map_err(erro)?).map_err(erro)?;
    *SESSAO.lock().map_err(erro)? = Some(Sessao { client_id: c.client_id, token, expira, fontes: None, ultima: None });
    Ok(())
}

/// Busca de novo os metadados de um jogo, mesmo que já tenham sido buscados ou que o IGDB não o tenha achado antes.
#[tauri::command]
pub async fn buscar_metadados(banco: State<'_, Banco>, id: String) -> Result<(), String> {
    credenciais()?;
    let pendente = banco
        .conn()?
        .query_row("SELECT loja, externo, titulo FROM jogos WHERE id = ?1", params![id], |r| {
            Ok(Pendente { id: id.clone(), loja: r.get(0)?, externo: r.get(1)?, titulo: r.get(2)? })
        })
        .map_err(erro)?;
    match preencher(&banco, vec![pendente]).await? {
        0 => Err("igdb-nao-encontrado".into()),
        _ => Ok(()),
    }
}

/// Metadados dos jogos ainda não buscados (exceto apps). Sem credenciais, não faz nada e devolve 0.
#[tauri::command]
pub async fn completar_metadados(banco: State<'_, Banco>) -> Result<usize, String> {
    if credenciais().is_err() {
        return Ok(0);
    }
    let pendentes = {
        let conn = banco.conn()?;
        let mut consulta = conn
            .prepare("SELECT id, loja, externo, titulo FROM jogos WHERE igdb_id IS NULL AND loja <> 'app'")
            .map_err(erro)?;
        let linhas = consulta
            .query_map([], |r| Ok(Pendente { id: r.get(0)?, loja: r.get(1)?, externo: r.get(2)?, titulo: r.get(3)? }))
            .map_err(erro)?;
        linhas.filter_map(Result::ok).collect::<Vec<_>>()
    };
    if pendentes.is_empty() {
        return Ok(0);
    }
    preencher(&banco, pendentes).await
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn titulo_de_rom_sem_marcas() {
        assert_eq!(limpar_titulo("Super Mario World (USA) [!]"), "Super Mario World");
        assert_eq!(limpar_titulo("Chrono Trigger"), "Chrono Trigger");
        assert_eq!(normalizar("The Witcher® 3: Wild Hunt"), normalizar("the witcher 3 wild hunt"));
    }

    #[test]
    fn aspas_escapadas() {
        assert_eq!(aspas(r#"Say "Hi" \o/"#), r#""Say \"Hi\" \\o/""#);
    }

    #[test]
    fn fontes_por_nome() {
        assert_eq!(loja_da_fonte("Steam"), Some("steam"));
        assert_eq!(loja_da_fonte("GOG"), Some("gog"));
        assert_eq!(loja_da_fonte("Epic Game Store"), Some("epic"));
        assert_eq!(loja_da_fonte("Ubisoft Connect"), Some("ubisoft"));
        assert_eq!(loja_da_fonte("Steam Workshop"), None);
    }

    #[test]
    fn le_metadados_do_jogo() {
        let jogo = json!({
            "id": 1942, "summary": " Geralt. ", "first_release_date": 1431993600, "total_rating": 92.6,
            "genres": [{"name": "Role-playing (RPG)"}, {"name": "Adventure"}],
            "involved_companies": [
                {"company": {"name": "CD Projekt RED"}, "developer": true, "publisher": false},
                {"company": {"name": "CD Projekt"}, "developer": false, "publisher": true},
                {"company": {"name": "WB Games"}, "developer": false, "publisher": true}
            ]
        });
        assert_eq!(
            ler_metadados(&jogo),
            Metadados {
                descricao: Some("Geralt.".into()),
                generos: Some("Role-playing (RPG)|Adventure".into()),
                lancamento: Some(1431993600),
                nota: Some(93),
                desenvolvedora: Some("CD Projekt RED".into()),
                publicadora: Some("CD Projekt, WB Games".into()),
            }
        );
        assert_eq!(ler_metadados(&json!({})), Metadados::default());
    }
}
