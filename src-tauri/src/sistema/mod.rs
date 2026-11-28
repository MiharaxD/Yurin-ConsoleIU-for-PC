//! Configurações do sistema com tela própria no Yurin: Áudio, Rede (Wi-Fi), Tela e Energia. O resto
//! abre a página certa do Configurações do Windows (`ms-settings:`), com o mouse virtual ligado nele.
//! Tudo por APIs públicas do Windows (Core Audio, WLAN, GDI/DisplayConfig, Power), exceto a troca do
//! dispositivo de áudio padrão, que usa a interface não documentada `IPolicyConfig` (a mesma de
//! utilitários como o SoundSwitch).

#[cfg(windows)]
pub mod audio;
#[cfg(windows)]
pub mod energia;
#[cfg(windows)]
pub mod midia;
#[cfg(windows)]
pub mod tela;
#[cfg(windows)]
pub mod wifi;

use tauri::State;
use tauri_plugin_opener::OpenerExt;

use crate::biblioteca::Banco;

/// Roda `f` numa thread própria com COM em modo MTA: os comandos síncronos do Tauri rodam na thread
/// principal, que já é STA (WebView2), e algumas APIs pedem MTA.
#[cfg(windows)]
pub fn em_thread_com<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    std::thread::spawn(move || {
        // SAFETY: inicia e encerra o COM nesta thread, que só existe para esta chamada.
        let iniciou = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let resultado = f();
        if iniciou {
            unsafe { CoUninitialize() };
        }
        resultado
    })
    .join()
    .map_err(|_| "falha-sistema".to_string())?
}

/// Texto UTF-16 terminado em zero (array fixo do Windows) → String.
pub fn de_utf16(buffer: &[u16]) -> String {
    let fim = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..fim])
}

/// Páginas do Configurações do Windows que o Yurin abre (lista fechada, sem URI vinda da UI).
fn pagina(id: &str) -> Option<&'static str> {
    Some(match id {
        "inicio" => "ms-settings:",
        "bluetooth" => "ms-settings:bluetooth",
        "rede" => "ms-settings:network-status",
        "wifi" => "ms-settings:network-wifi",
        "som" => "ms-settings:sound",
        "tela" => "ms-settings:display",
        "energia" => "ms-settings:powersleep",
        "atualizacoes" => "ms-settings:windowsupdate",
        "dataHora" => "ms-settings:dateandtime",
        "contas" => "ms-settings:yourinfo",
        "apps" => "ms-settings:appsfeatures",
        _ => return None,
    })
}

/// Abre uma página do Configurações do Windows. O app de Configurações é UWP: a janela da frente
/// pertence ao `ApplicationFrameHost.exe`, então os dois ganham o perfil de mouse virtual.
#[tauri::command]
pub fn abrir_configuracao_windows(app: tauri::AppHandle, banco: State<'_, Banco>, pagina_id: String) -> Result<(), String> {
    let uri = pagina(&pagina_id).ok_or_else(|| "pagina-desconhecida".to_string())?;
    if let Some(raiz) = std::env::var_os("SystemRoot").map(std::path::PathBuf::from) {
        let conn = banco.conn()?;
        for exe in [raiz.join("System32").join("ApplicationFrameHost.exe"), raiz.join("ImmersiveControlPanel").join("SystemSettings.exe")] {
            crate::entrada::garantir_perfil_mouse(&conn, &exe);
        }
    }
    app.opener().open_url(uri, None::<&str>).map_err(crate::biblioteca::erro)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Lê (sem mudar nada) áudio, Wi-Fi, monitores e planos deste PC: `cargo test -- --ignored --nocapture`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn sistema_do_pc() {
        use tauri::async_runtime::block_on;
        println!("audio: {}", serde_json::to_string(&block_on(audio::estado_audio())).unwrap());
        println!("wifi: {}", serde_json::to_string(&block_on(wifi::estado_wifi())).unwrap());
        println!("monitores: {}", serde_json::to_string(&tela::monitores()).unwrap().chars().take(600).collect::<String>());
        println!("planos: {}", serde_json::to_string(&energia::planos_de_energia()).unwrap());
        println!("midia: {}", serde_json::to_string(&block_on(midia::midia_atual())).unwrap());
    }

    #[test]
    fn paginas_conhecidas() {
        assert_eq!(pagina("bluetooth"), Some("ms-settings:bluetooth"));
        assert_eq!(pagina("ms-settings:qualquer"), None);
        assert_eq!(de_utf16(&[0x4F, 0x69, 0, 0x78]), "Oi");
    }
}
