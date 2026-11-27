//! Arte das ROMs pelo ScreenScraper (API v2), achadas por hash do arquivo. A API exige credenciais de
//! desenvolvedor (devid/devpassword) e aceita a conta do usuário (mais cota). Todas ficam no Gerenciador
//! de Credenciais do Windows, cadastradas em Configurações; nada no código nem no banco.

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::Mutex;

use md5::{Digest, Md5};
use reqwest::Url;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::Sha1;

use super::steamgriddb::OpcaoArte;
use super::{arte, erro, Banco};

const API: &str = "https://api.screenscraper.fr/api2/";
const SERVICO_CREDENCIAL: &str = "app.yurin.console";
const USUARIO_CREDENCIAL: &str = "screenscraper";
/// Acima disso a ROM (em geral uma ISO) é buscada pelo nome e tamanho, sem ler o arquivo inteiro.
const MAXIMO_PARA_HASH: u64 = 128 * 1024 * 1024;
/// `ss_id` gravado quando o ScreenScraper não conhece a ROM: a busca automática não gasta cota com ela de novo.
const NAO_ACHADO: i64 = -1;
/// Ordem de preferência das regiões das mídias; sem nenhuma delas, vale a primeira da lista.
const REGIOES: [&str; 6] = ["wor", "us", "eu", "br", "ss", "jp"];

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Credenciais {
    devid: String,
    devpassword: String,
    /// Conta do usuário no ScreenScraper (opcional).
    ssid: Option<String>,
    sspassword: Option<String>,
}

/// Mídia do jogo: tipo do ScreenScraper (`box-2D`, `fanart`…), região e URL.
#[derive(Clone)]
struct Midia {
    tipo: String,
    regiao: String,
    url: String,
}

/// Mídias por jogo nesta execução: trocar de aba na tela de arte não repete a consulta (nem gasta cota).
static CACHE: Mutex<Option<HashMap<String, Vec<Midia>>>> = Mutex::new(None);

fn credencial() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICO_CREDENCIAL, USUARIO_CREDENCIAL).map_err(erro)
}

fn credenciais() -> Result<Credenciais, String> {
    let texto = credencial()?.get_password().map_err(|_| "sem-screenscraper".to_string())?;
    serde_json::from_str(&texto).map_err(|_| "sem-screenscraper".to_string())
}

pub fn configurado() -> bool {
    credenciais().is_ok()
}

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("Yurin/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(erro)
}

fn endpoint(recurso: &str, cred: &Credenciais, consulta: &[(&str, String)]) -> Result<Url, String> {
    let mut url = Url::parse(API).map_err(erro)?.join(recurso).map_err(erro)?;
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("devid", &cred.devid)
            .append_pair("devpassword", &cred.devpassword)
            .append_pair("softname", concat!("Yurin", env!("CARGO_PKG_VERSION")))
            .append_pair("output", "json");
        if let (Some(ssid), Some(senha)) = (&cred.ssid, &cred.sspassword) {
            q.append_pair("ssid", ssid).append_pair("sspassword", senha);
        }
        for (chave, valor) in consulta {
            q.append_pair(chave, valor);
        }
    }
    Ok(url)
}

/// Código de erro do Yurin para a resposta do ScreenScraper (HTTP e textos de erro que vêm com 200).
fn erro_da_resposta(status: u16, corpo: &str) -> Option<&'static str> {
    let corpo = corpo.to_lowercase();
    match status {
        403 => Some("credenciais-screenscraper"),
        404 => Some("rom-nao-encontrada"),
        429 | 430 | 431 => Some("cota-screenscraper"),
        401 | 423 | 426 => Some("screenscraper-indisponivel"),
        _ if corpo.contains("identifiants") || corpo.contains("erreur de login") => Some("credenciais-screenscraper"),
        _ if corpo.contains("erreur : rom") || corpo.contains("non trouv") => Some("rom-nao-encontrada"),
        _ if corpo.contains("quota") || corpo.contains("trop de") => Some("cota-screenscraper"),
        _ => None,
    }
}

async fn get(url: Url) -> Result<Value, String> {
    let resposta = cliente()?.get(url).send().await.map_err(|e| erro(e.without_url()))?;
    let status = resposta.status().as_u16();
    let corpo = resposta.text().await.map_err(|e| erro(e.without_url()))?;
    if let Some(codigo) = erro_da_resposta(status, &corpo) {
        return Err(codigo.into());
    }
    if status >= 400 {
        return Err(format!("ScreenScraper respondeu {status}"));
    }
    // Erros sem código próprio chegam como texto simples, não JSON.
    serde_json::from_str(&corpo).map_err(|_| format!("ScreenScraper: {}", corpo.chars().take(120).collect::<String>()))
}

#[tauri::command]
pub fn screenscraper_configurado() -> bool {
    configurado()
}

/// Valida as credenciais numa consulta e guarda no Gerenciador de Credenciais. `None` apaga.
#[tauri::command]
pub async fn definir_credenciais_screenscraper(credenciais: Option<Credenciais>) -> Result<(), String> {
    let entrada = credencial()?;
    let limpo = |s: Option<String>| s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let Some(c) = credenciais else {
        return match entrada.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(erro(e)),
        };
    };
    let c = Credenciais {
        devid: c.devid.trim().to_string(),
        devpassword: c.devpassword.trim().to_string(),
        ssid: limpo(c.ssid),
        sspassword: limpo(c.sspassword),
    };
    if c.devid.is_empty() || c.devpassword.is_empty() {
        return Err("credenciais-screenscraper".into());
    }
    // Com conta, a consulta do usuário valida as duas coisas; sem conta, a da infraestrutura valida as de dev.
    let recurso = if c.ssid.is_some() && c.sspassword.is_some() { "ssuserInfos.php" } else { "ssinfraInfos.php" };
    get(endpoint(recurso, &c, &[])?).await?;
    entrada.set_password(&serde_json::to_string(&c).map_err(erro)?).map_err(erro)?;
    if let Ok(mut cache) = CACHE.lock() {
        *cache = None;
    }
    Ok(())
}

/// Id de sistema do ScreenScraper pelo perfil do emulador (e pela extensão quando o perfil cobre vários).
/// Sem id, a busca vale só pelo hash. Dolphin cobre GameCube e Wii: fica sem id.
fn sistema(perfil: &str, extensao: &str) -> Option<u32> {
    let por_extensao = match extensao {
        "gb" => Some(9),
        "gbc" => Some(10),
        _ => None,
    };
    let por_perfil = match perfil {
        "retroarch-nes" => 3,
        "retroarch-snes" => 4,
        "retroarch-n64" => 14,
        "retroarch-gba" | "mgba" => 12,
        "retroarch-md" => 1,
        "duckstation" => 57,
        "pcsx2" => 58,
        "rpcs3" => 59,
        "ppsspp" => 61,
        "melonds" => 15,
        "azahar" => 17,
        "cemu" => 18,
        "xemu" => 32,
        _ => return None,
    };
    if matches!(perfil, "retroarch-gba" | "mgba") {
        return por_extensao.or(Some(por_perfil));
    }
    Some(por_perfil)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Parâmetros de busca da ROM: hashes (CRC32, MD5 e SHA-1) até o limite de tamanho, nome e tamanho sempre.
fn consulta_da_rom(caminho: &Path, perfil: &str) -> Result<Vec<(&'static str, String)>, String> {
    let tamanho = std::fs::metadata(caminho).map_err(erro)?.len();
    let nome = caminho.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let extensao = caminho.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mut consulta = vec![("romtype", "rom".to_string()), ("romnom", nome), ("romtaille", tamanho.to_string())];
    if let Some(id) = sistema(perfil, &extensao) {
        consulta.push(("systemeid", id.to_string()));
    }
    if tamanho <= MAXIMO_PARA_HASH {
        let mut arquivo = std::fs::File::open(caminho).map_err(erro)?;
        let (mut crc, mut md5, mut sha1) = (crc32fast::Hasher::new(), Md5::new(), Sha1::new());
        let mut bloco = vec![0u8; 1 << 20];
        loop {
            let lidos = arquivo.read(&mut bloco).map_err(erro)?;
            if lidos == 0 {
                break;
            }
            crc.update(&bloco[..lidos]);
            md5.update(&bloco[..lidos]);
            sha1.update(&bloco[..lidos]);
        }
        consulta.push(("crc", format!("{:08X}", crc.finalize())));
        consulta.push(("md5", hex(&md5.finalize())));
        consulta.push(("sha1", hex(&sha1.finalize())));
    }
    Ok(consulta)
}

fn midias_do_jogo(jogo: &Value) -> Vec<Midia> {
    jogo["medias"]
        .as_array()
        .map(|lista| {
            lista
                .iter()
                .filter_map(|m| {
                    Some(Midia {
                        tipo: m["type"].as_str()?.to_string(),
                        regiao: m["region"].as_str().unwrap_or_default().to_string(),
                        url: m["url"].as_str()?.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Tipos do ScreenScraper que servem para cada tipo de arte do Yurin, do melhor ao reserva.
fn tipos_ss(tipo: &str) -> &'static [&'static str] {
    match tipo {
        "capa" => &["box-2D"],
        "banner" => &["fanart", "ss", "sstitle"],
        "logo" => &["wheel-hd", "wheel"],
        _ => &[],
    }
}

/// Mídias de um tipo de arte, na ordem de preferência (tipo, depois região).
fn opcoes_de(midias: &[Midia], tipo: &str) -> Vec<Midia> {
    let mut saida = Vec::new();
    for tipo_ss in tipos_ss(tipo) {
        let mut do_tipo: Vec<&Midia> = midias.iter().filter(|m| m.tipo == *tipo_ss).collect();
        do_tipo.sort_by_key(|m| REGIOES.iter().position(|r| *r == m.regiao).unwrap_or(REGIOES.len()));
        saida.extend(do_tipo.into_iter().cloned());
    }
    saida
}

/// ROM e perfil do emulador de um jogo; `None` se não for ROM.
fn rom_do_jogo(banco: &Banco, id: &str) -> Result<Option<(String, String)>, String> {
    banco
        .conn()?
        .query_row(
            "SELECT j.iniciar, e.perfil FROM jogos j JOIN emuladores e ON e.id = j.emulador
             WHERE j.id = ?1 AND j.loja = 'rom'",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(erro)
}

/// Consulta o jogo (ou usa o cache) e grava o id do ScreenScraper, ou `NAO_ACHADO`.
async fn midias(banco: &Banco, id: &str) -> Result<Vec<Midia>, String> {
    if let Some(m) = CACHE.lock().ok().and_then(|c| c.as_ref().and_then(|c| c.get(id).cloned())) {
        return Ok(m);
    }
    let cred = credenciais()?;
    let (rom, perfil) = rom_do_jogo(banco, id)?.ok_or_else(|| "rom-nao-encontrada".to_string())?;
    let caminho = Path::new(&rom).to_path_buf();
    let consulta = tauri::async_runtime::spawn_blocking(move || consulta_da_rom(&caminho, &perfil))
        .await
        .map_err(erro)??;
    let resultado = get(endpoint("jeuInfos.php", &cred, &consulta)?).await;
    let jogo = match resultado {
        Ok(v) => v["response"]["jeu"].clone(),
        Err(e) => {
            if e == "rom-nao-encontrada" {
                banco.conn()?.execute("UPDATE jogos SET ss_id = ?1 WHERE id = ?2", params![NAO_ACHADO, id]).map_err(erro)?;
            }
            return Err(e);
        }
    };
    let ss_id = jogo["id"].as_str().and_then(|s| s.parse::<i64>().ok()).or(jogo["id"].as_i64()).unwrap_or(NAO_ACHADO);
    banco.conn()?.execute("UPDATE jogos SET ss_id = ?1 WHERE id = ?2", params![ss_id, id]).map_err(erro)?;
    let lista = midias_do_jogo(&jogo);
    if let Ok(mut cache) = CACHE.lock() {
        cache.get_or_insert_with(HashMap::new).insert(id.to_string(), lista.clone());
    }
    Ok(lista)
}

/// Opções de arte de uma ROM para a tela de arte.
pub async fn opcoes(banco: &Banco, id: &str, tipo: &str) -> Result<Vec<OpcaoArte>, String> {
    arte::coluna(tipo)?;
    let lista = midias(banco, id).await?;
    Ok(opcoes_de(&lista, tipo).into_iter().map(|m| OpcaoArte::screenscraper(m.url)).collect())
}

/// Só baixa do próprio ScreenScraper (as URLs vêm das opções devolvidas por ele).
pub fn origem_permitida(url: &Url) -> bool {
    let host = url.host_str().unwrap_or_default();
    url.scheme() == "https" && (host == "screenscraper.fr" || host.ends_with(".screenscraper.fr"))
}

/// Preenche capa, fundo e logo que faltam nas ROMs instaladas. ROMs que o ScreenScraper não conhece
/// (`ss_id` = -1) ficam de fora. Para na primeira falha de credencial ou de cota. Devolve quantas baixou.
pub async fn completar(banco: &Banco) -> Result<usize, String> {
    if !configurado() {
        return Ok(0);
    }
    let faltando: Vec<(String, Vec<&'static str>)> = {
        let conn = banco.conn()?;
        let mut consulta = conn
            .prepare(
                "SELECT id, capa IS NULL, banner IS NULL, logo IS NULL FROM jogos
                 WHERE loja = 'rom' AND instalado = 1 AND (ss_id IS NULL OR ss_id <> ?1)
                   AND (capa IS NULL OR banner IS NULL OR logo IS NULL)",
            )
            .map_err(erro)?;
        let linhas = consulta
            .query_map(params![NAO_ACHADO], |r| {
                let tipos = [("capa", r.get::<_, bool>(1)?), ("banner", r.get(2)?), ("logo", r.get(3)?)]
                    .into_iter()
                    .filter_map(|(t, falta)| falta.then_some(t))
                    .collect::<Vec<_>>();
                Ok((r.get::<_, String>(0)?, tipos))
            })
            .map_err(erro)?;
        linhas.filter_map(Result::ok).collect()
    };

    let mut baixadas = 0;
    for (id, tipos) in faltando {
        let lista = match midias(banco, &id).await {
            Ok(l) => l,
            Err(e) if e == "rom-nao-encontrada" => continue,
            Err(e) => return if baixadas > 0 { Ok(baixadas) } else { Err(e) },
        };
        for tipo in tipos {
            if let Some(m) = opcoes_de(&lista, tipo).first() {
                if baixar(banco, &id, tipo, &m.url).await.is_ok() {
                    baixadas += 1;
                }
            }
        }
    }
    Ok(baixadas)
}

pub async fn baixar(banco: &Banco, id: &str, tipo: &str, url: &str) -> Result<(), String> {
    let url = Url::parse(url).map_err(erro)?;
    if !origem_permitida(&url) {
        return Err("origem de imagem não permitida".into());
    }
    let bytes = cliente()?
        .get(url)
        .send()
        .await
        .map_err(|e| erro(e.without_url()))?
        .error_for_status()
        .map_err(|e| erro(e.without_url()))?
        .bytes()
        .await
        .map_err(|e| erro(e.without_url()))?;
    arte::salvar(banco, id, tipo, &bytes)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn m(tipo: &str, regiao: &str) -> Midia {
        Midia { tipo: tipo.into(), regiao: regiao.into(), url: format!("https://x.screenscraper.fr/{tipo}-{regiao}") }
    }

    #[test]
    fn prefere_tipo_e_regiao() {
        let lista = [m("box-2D", "jp"), m("box-2D", "us"), m("ss", "wor"), m("fanart", ""), m("wheel", "eu"), m("wheel-hd", "jp")];
        let capas: Vec<_> = opcoes_de(&lista, "capa").into_iter().map(|m| m.regiao).collect();
        assert_eq!(capas, ["us", "jp"]);
        assert_eq!(opcoes_de(&lista, "banner")[0].tipo, "fanart");
        assert_eq!(opcoes_de(&lista, "logo")[0].tipo, "wheel-hd");
        assert!(opcoes_de(&lista, "icone").is_empty());
    }

    #[test]
    fn erros_por_status_e_texto() {
        assert_eq!(erro_da_resposta(403, ""), Some("credenciais-screenscraper"));
        assert_eq!(erro_da_resposta(200, "Erreur de login : Verifier vos identifiants developpeur !"), Some("credenciais-screenscraper"));
        assert_eq!(erro_da_resposta(404, ""), Some("rom-nao-encontrada"));
        assert_eq!(erro_da_resposta(430, ""), Some("cota-screenscraper"));
        assert_eq!(erro_da_resposta(200, "{\"response\":{}}"), None);
    }

    #[test]
    fn hashes_e_sistema() {
        let caminho = std::env::temp_dir().join(format!("yurin-teste-rom-{}.gbc", std::process::id()));
        std::fs::write(&caminho, b"abc").unwrap();
        let consulta: HashMap<_, _> = consulta_da_rom(&caminho, "mgba").unwrap().into_iter().collect();
        assert_eq!(consulta["crc"], "352441C2");
        assert_eq!(consulta["md5"], "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(consulta["sha1"], "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(consulta["romtaille"], "3");
        assert_eq!(consulta["systemeid"], "10");
        assert_eq!(sistema("dolphin", "iso"), None);
        let _ = std::fs::remove_file(caminho);
    }

    #[test]
    fn so_baixa_do_screenscraper() {
        assert!(origem_permitida(&Url::parse("https://neoclone.screenscraper.fr/api2/mediaJeu.php").unwrap()));
        assert!(!origem_permitida(&Url::parse("https://screenscraper.fr.exemplo.com/x").unwrap()));
        assert!(!origem_permitida(&Url::parse("http://www.screenscraper.fr/x").unwrap()));
    }
}
