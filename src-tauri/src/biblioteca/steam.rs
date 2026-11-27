//! Jogos instalados da Steam: bibliotecas de `libraryfolders.vdf` e um `appmanifest_<id>.acf` por jogo.

use std::fs;
use std::path::{Path, PathBuf};

use super::vdf;
use super::Encontrado;

/// Ferramentas e runtimes que a Steam instala como "apps", mas não são jogos.
const IGNORAR_APPIDS: &[&str] = &["228980", "250820", "1070560", "1391110", "1493710", "1628350"];
const IGNORAR_NOMES: &[&str] = &["Steamworks Common", "Proton", "Steam Linux Runtime", "Redistributable", "SteamVR"];

/// Bit "FullyInstalled" de `StateFlags`; os demais bits (ex.: atualização pendente) não tiram o jogo da lista.
const TOTALMENTE_INSTALADO: u32 = 4;

/// Pasta da Steam, lida do registro do Windows.
fn pasta_steam() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        use winreg::RegKey;
        let usuario = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Software\Valve\Steam")
            .and_then(|k| k.get_value::<String, _>("SteamPath"));
        let maquina = || {
            RegKey::predef(HKEY_LOCAL_MACHINE)
                .open_subkey(r"SOFTWARE\WOW6432Node\Valve\Steam")
                .and_then(|k| k.get_value::<String, _>("InstallPath"))
        };
        let caminho = usuario.or_else(|_| maquina()).ok()?;
        let caminho = PathBuf::from(caminho.replace('/', "\\"));
        caminho.is_dir().then_some(caminho)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn bibliotecas(steam: &Path) -> Vec<PathBuf> {
    let mut pastas = vec![steam.to_path_buf()];
    if let Ok(fonte) = fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")) {
        let raiz = vdf::ler(&fonte);
        if let Some(libs) = raiz.get("libraryfolders") {
            for (_, lib) in libs.filhos() {
                if let Some(caminho) = lib.texto("path") {
                    let caminho = PathBuf::from(caminho);
                    if !pastas.iter().any(|p| p.as_os_str().eq_ignore_ascii_case(caminho.as_os_str())) {
                        pastas.push(caminho);
                    }
                }
            }
        }
    }
    pastas
}

fn ler_manifesto(caminho: &Path, steamapps: &Path) -> Option<Encontrado> {
    let fonte = fs::read_to_string(caminho).ok()?;
    let raiz = vdf::ler(&fonte);
    let app = raiz.get("AppState")?;
    let appid = app.texto("appid")?;
    let nome = app.texto("name")?.trim();
    let flags: u32 = app.texto("StateFlags")?.parse().ok()?;

    if flags & TOTALMENTE_INSTALADO == 0
        || IGNORAR_APPIDS.contains(&appid)
        || IGNORAR_NOMES.iter().any(|n| nome.contains(n))
    {
        return None;
    }

    let pasta = app
        .texto("installdir")
        .map(|d| steamapps.join("common").join(d).to_string_lossy().into_owned());

    Some(Encontrado {
        loja: "steam",
        externo: appid.to_string(),
        titulo: nome.to_string(),
        pasta,
        iniciar: format!("steam://rungameid/{appid}"),
        argumentos: None,
    })
}

/// Lista os jogos instalados. `None` se a Steam não estiver instalada.
pub fn instalados() -> Option<Vec<Encontrado>> {
    let steam = pasta_steam()?;
    let mut jogos: Vec<Encontrado> = Vec::new();
    for biblioteca in bibliotecas(&steam) {
        let steamapps = biblioteca.join("steamapps");
        let Ok(entradas) = fs::read_dir(&steamapps) else { continue };
        for entrada in entradas.flatten() {
            let nome = entrada.file_name().to_string_lossy().to_lowercase();
            if nome.starts_with("appmanifest_") && nome.ends_with(".acf") {
                if let Some(jogo) = ler_manifesto(&entrada.path(), &steamapps) {
                    if !jogos.iter().any(|j| j.externo == jogo.externo) {
                        jogos.push(jogo);
                    }
                }
            }
        }
    }
    Some(jogos)
}

/// Tempo jogado e última partida de um jogo, segundo a Steam.
pub struct Tempo {
    pub appid: String,
    pub segundos: i64,
    /// Segundos desde 1970 (UTC).
    pub ultima: Option<i64>,
}

/// Conta logada na Steam agora (registro), se houver.
fn usuario_ativo() -> Option<u32> {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        let id: u32 = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Software\Valve\Steam\ActiveProcess")
            .and_then(|k| k.get_value("ActiveUser"))
            .ok()?;
        (id != 0).then_some(id)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Diferença entre o SteamID64 e o id de conta de 32 bits (contas individuais).
const BASE_STEAMID64: u64 = 76561197960265728;

/// SteamID64 da conta da Steam neste PC: a logada agora ou, sem ninguém logado, a marcada como mais
/// recente em `config\loginusers.vdf`.
pub fn steamid64() -> Option<String> {
    if let Some(id) = usuario_ativo() {
        return Some((BASE_STEAMID64 + u64::from(id)).to_string());
    }
    let fonte = fs::read_to_string(pasta_steam()?.join("config").join("loginusers.vdf")).ok()?;
    conta_recente(&fonte)
}

fn conta_recente(fonte: &str) -> Option<String> {
    let raiz = vdf::ler(fonte);
    let contas = raiz.get("users")?.filhos();
    contas
        .iter()
        .find(|(_, conta)| conta.texto("MostRecent") == Some("1"))
        .or(contas.first())
        .map(|(id, _)| id.clone())
        .filter(|id| id.parse::<u64>().is_ok())
}

/// `userdata\<conta>\config\localconfig.vdf` da conta logada; sem ninguém logado, o mexido por último.
fn localconfig(steam: &Path) -> Option<PathBuf> {
    let userdata = steam.join("userdata");
    let arquivo = |conta: &Path| conta.join("config").join("localconfig.vdf");
    if let Some(id) = usuario_ativo() {
        let caminho = arquivo(&userdata.join(id.to_string()));
        if caminho.is_file() {
            return Some(caminho);
        }
    }
    fs::read_dir(&userdata)
        .ok()?
        .flatten()
        .map(|conta| arquivo(&conta.path()))
        .filter_map(|caminho| Some((caminho.metadata().ok()?.modified().ok()?, caminho)))
        .max_by_key(|(quando, _)| *quando)
        .map(|(_, caminho)| caminho)
}

/// Lê `Playtime` (minutos) e `LastPlayed` de cada app em `Software > Valve > Steam > apps`.
fn tempos_de(fonte: &str) -> Vec<Tempo> {
    let raiz = vdf::ler(fonte);
    let apps = ["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"]
        .iter()
        .try_fold(&raiz, |no, chave| no.get(chave));
    let Some(apps) = apps else { return Vec::new() };
    apps.filhos()
        .iter()
        .filter_map(|(appid, app)| {
            let minutos: i64 = app.texto("Playtime").and_then(|t| t.parse().ok()).unwrap_or(0);
            let ultima = app.texto("LastPlayed").and_then(|t| t.parse().ok()).filter(|&t: &i64| t > 0);
            (minutos > 0 || ultima.is_some()).then(|| Tempo { appid: appid.clone(), segundos: minutos * 60, ultima })
        })
        .collect()
}

/// Tempos da conta da Steam neste PC (vazio se não houver Steam ou arquivo).
pub fn tempos() -> Vec<Tempo> {
    pasta_steam()
        .and_then(|steam| localconfig(&steam))
        .and_then(|caminho| fs::read_to_string(caminho).ok())
        .map(|fonte| tempos_de(&fonte))
        .unwrap_or_default()
}

#[cfg(test)]
mod testes {
    #[test]
    fn le_tempo_e_ultima_partida() {
        let fonte = r#""UserLocalConfigStore" { "Software" { "Valve" { "Steam" { "apps" {
            "10" { "LastPlayed" "1759772039" "Playtime" "3" }
            "760" { "cloud" { "used_files" "178" } }
            "20" { "Playtime" "90" "LastPlayed" "0" }
        } } } } }"#;
        let tempos = super::tempos_de(fonte);
        assert_eq!(tempos.len(), 2);
        assert_eq!((tempos[0].appid.as_str(), tempos[0].segundos, tempos[0].ultima), ("10", 180, Some(1759772039)));
        assert_eq!((tempos[1].segundos, tempos[1].ultima), (5400, None));
    }

    /// Lê a Steam real do PC: `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn lista_instalados_nesta_maquina() {
        let jogos = super::instalados().expect("Steam não encontrada");
        for j in &jogos {
            println!("{} | {} | {:?}", j.externo, j.titulo, j.pasta);
        }
        assert!(!jogos.is_empty());
        let tempos = super::tempos();
        let com_tempo = jogos.iter().filter(|j| tempos.iter().any(|t| t.appid == j.externo && t.segundos > 0)).count();
        println!("tempos lidos: {} apps; instalados com tempo: {com_tempo}", tempos.len());
    }

    #[test]
    fn conta_mais_recente() {
        let fonte = r#""users" { "76561197960265729" { "MostRecent" "0" } "76561197960265730" { "MostRecent" "1" } }"#;
        assert_eq!(super::conta_recente(fonte).as_deref(), Some("76561197960265730"));
    }
}
