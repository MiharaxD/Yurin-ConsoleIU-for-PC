//! Aba Web: abre o Brave com um endereço ou uma busca. O executável vem da configuração
//! (`brave_caminho`, escolhido na interface) ou é procurado no registro (App Paths) e nas pastas
//! padrão de instalação, a partir das variáveis de ambiente. O Brave ganha o perfil "mouse virtual"
//! na primeira vez (sem sobrescrever o que o usuário escolheu no menu rápido).

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{params, Connection, OptionalExtension};
use tauri::State;

use crate::biblioteca::{erro, Banco};

const CHAVE_CAMINHO: &str = "brave_caminho";
const CHAVE_TELA_CHEIA: &str = "web_tela_cheia";
/// Busca do próprio Brave para o que não parece endereço.
const BUSCA: &str = "https://search.brave.com/search?q=";

/// Texto digitado → URL: endereço com http(s) fica como está; algo como `site.com` ganha https://; o
/// resto vira busca. Nunca devolve algo que o Brave leria como opção de linha de comando.
pub fn endereco_para_url(texto: &str) -> Option<String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return None;
    }
    let minusculo = texto.to_lowercase();
    if (minusculo.starts_with("https://") || minusculo.starts_with("http://")) && !texto.contains(char::is_whitespace) {
        return Some(texto.to_string());
    }
    let parece_endereco = !texto.contains(char::is_whitespace)
        && !texto.starts_with('-')
        && !texto.contains("://")
        && (minusculo.starts_with("localhost")
            || texto.split('/').next().is_some_and(|host| {
                let partes: Vec<&str> = host.split('.').collect();
                partes.len() >= 2 && partes.iter().all(|p| !p.is_empty())
            }));
    Some(if parece_endereco { format!("https://{texto}") } else { format!("{BUSCA}{}", codificar(texto)) })
}

/// Codificação de consulta (application/x-www-form-urlencoded).
fn codificar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len() * 3);
    for b in texto.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => saida.push(b as char),
            b' ' => saida.push('+'),
            _ => saida.push_str(&format!("%{b:02X}")),
        }
    }
    saida
}

fn ler(conn: &Connection, chave: &str) -> Option<String> {
    conn.query_row("SELECT valor FROM config WHERE chave = ?1", params![chave], |r| r.get(0))
        .optional()
        .ok()
        .flatten()
}

/// Brave configurado ou encontrado no sistema.
fn localizar(conn: &Connection) -> Option<PathBuf> {
    if let Some(caminho) = ler(conn, CHAVE_CAMINHO).map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(caminho);
    }
    do_registro().filter(|p| p.is_file()).or_else(|| {
        let relativo = Path::new("BraveSoftware").join("Brave-Browser").join("Application").join("brave.exe");
        ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
            .iter()
            .filter_map(|var| std::env::var_os(var))
            .map(|base| PathBuf::from(base).join(&relativo))
            .find(|p| p.is_file())
    })
}

#[cfg(windows)]
fn do_registro() -> Option<PathBuf> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;
    const APP_PATHS: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\brave.exe";
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().find_map(|raiz| {
        let valor: String = RegKey::predef(raiz).open_subkey(APP_PATHS).ok()?.get_value("").ok()?;
        Some(PathBuf::from(valor.trim().trim_matches('"')))
    })
}

#[cfg(not(windows))]
fn do_registro() -> Option<PathBuf> {
    None
}

/// Caminho do Brave, ou `None` se não estiver instalado nem configurado.
#[tauri::command]
pub fn caminho_brave(banco: State<'_, Banco>) -> Result<Option<String>, String> {
    Ok(localizar(&*banco.conn()?).map(|p| p.to_string_lossy().into_owned()))
}

/// Grava o executável escolhido pelo usuário (quando a busca automática não acha o Brave).
#[tauri::command]
pub fn definir_brave(banco: State<'_, Banco>, caminho: String) -> Result<(), String> {
    let exe = PathBuf::from(caminho.trim());
    let eh_exe = exe.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
    if !eh_exe || !exe.is_file() {
        return Err("executavel-invalido".into());
    }
    banco
        .conn()?
        .execute(
            "INSERT INTO config (chave, valor) VALUES (?1, ?2) ON CONFLICT(chave) DO UPDATE SET valor = excluded.valor",
            params![CHAVE_CAMINHO, exe.to_string_lossy()],
        )
        .map_err(erro)?;
    Ok(())
}

/// URL que o texto vira (para salvar sites); erro se estiver vazio.
#[tauri::command]
pub fn normalizar_endereco(texto: String) -> Result<String, String> {
    endereco_para_url(&texto).ok_or_else(|| "endereco-vazio".into())
}

/// Abre o Brave, com o endereço ou a busca se houver texto. Com o Brave já aberto, vira uma aba nova.
#[tauri::command]
pub fn abrir_brave(banco: State<'_, Banco>, texto: Option<String>) -> Result<(), String> {
    let conn = banco.conn()?;
    let exe = localizar(&conn).ok_or_else(|| "brave-nao-encontrado".to_string())?;
    let mut comando = std::process::Command::new(&exe);
    let tela_cheia = ler(&conn, CHAVE_TELA_CHEIA).as_deref() != Some("0");
    if tela_cheia {
        comando.arg("--start-fullscreen");
    }
    if let Some(url) = texto.as_deref().and_then(endereco_para_url) {
        comando.arg(url);
    }
    crate::entrada::garantir_perfil_mouse(&conn, &exe);
    drop(conn);
    // Com o Brave já aberto, ele só abre uma aba na janela existente e ignora `--start-fullscreen`.
    let ja_aberto = crate::entrada::janela_do_exe(&exe).is_some();
    crate::entrada::permitir_foco();
    comando.spawn().map_err(erro)?;
    std::thread::spawn(move || trazer_brave(&exe, ja_aberto && tela_cheia));
    Ok(())
}

/// Espera a janela do Brave e a põe na frente (o Windows costuma deixá-la atrás do Yurin). Se ela já
/// existia, pede a tela cheia com F11 quando ainda não está.
fn trazer_brave(exe: &Path, pedir_tela_cheia: bool) {
    const TENTATIVAS: u32 = 60;
    const INTERVALO: Duration = Duration::from_millis(250);
    for _ in 0..TENTATIVAS {
        std::thread::sleep(INTERVALO);
        let Some(janela) = crate::entrada::janela_do_exe(exe) else { continue };
        // Dá tempo de a aba nova abrir antes de mexer na janela.
        std::thread::sleep(Duration::from_millis(400));
        let janela = crate::entrada::janela_do_exe(exe).unwrap_or(janela);
        crate::entrada::focar(janela);
        if pedir_tela_cheia && !crate::entrada::tela_cheia(janela) {
            std::thread::sleep(Duration::from_millis(200));
            if crate::entrada::janela_da_frente() == janela {
                crate::entrada::tocar_tecla(VK_F11);
            }
        }
        return;
    }
}

const VK_F11: u16 = 0x7A;

#[cfg(test)]
mod testes {
    use super::*;

    /// Mostra onde o Brave deste PC foi encontrado: `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn brave_do_pc() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE config (chave TEXT PRIMARY KEY, valor TEXT)").unwrap();
        println!("brave: {:?}", localizar(&conn));
    }

    #[test]
    fn endereco_ou_busca() {
        assert_eq!(endereco_para_url("  "), None);
        assert_eq!(endereco_para_url("youtube.com").unwrap(), "https://youtube.com");
        assert_eq!(endereco_para_url("https://x.org/a?b=1").unwrap(), "https://x.org/a?b=1");
        assert_eq!(endereco_para_url("localhost:1420").unwrap(), "https://localhost:1420");
        assert_eq!(endereco_para_url("receita de pão").unwrap(), format!("{BUSCA}receita+de+p%C3%A3o"));
        assert_eq!(endereco_para_url("--kiosk").unwrap(), format!("{BUSCA}--kiosk"));
        assert_eq!(endereco_para_url("javascript:alert(1)").unwrap(), format!("{BUSCA}javascript%3Aalert%281%29"));
        assert_eq!(endereco_para_url("fim.").unwrap(), format!("{BUSCA}fim."));
    }
}
