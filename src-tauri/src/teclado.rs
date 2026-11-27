//! Teclado virtual: janela `teclado` sempre no topo, presa à parte de baixo do monitor, que **não pega
//! o foco** (o app da frente continua recebendo as teclas). Digita por `SendInput` com caracteres
//! Unicode, sem injeção em processos. O botão Select (View no Xbox, Create/Share no PlayStation) abre e
//! fecha com o Yurin ou um app de mouse virtual na frente; o menu rápido abre em qualquer janela.
//! Enquanto aberto, o controle vai só para ele, no evento `controle-teclado`.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

use crate::entrada::{self, Modo};

pub const ROTULO: &str = "teclado";
pub const EVENTO_CONTROLE: &str = "controle-teclado";
/// Avisa a UI do teclado para zerar o estado (Shift, acentos, eco).
const EVENTO_ABERTO: &str = "teclado-aberto";

/// Tamanho do painel em pixels lógicos e a folga até a borda de baixo.
const LARGURA: f64 = 1180.0;
const ALTURA: f64 = 430.0;
const MARGEM: f64 = 32.0;

static ABERTO: AtomicBool = AtomicBool::new(false);

pub fn aberto() -> bool {
    ABERTO.load(Ordering::SeqCst)
}

/// Cria a janela escondida na inicialização, para abrir sem atraso.
pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, ROTULO, WebviewUrl::App("index.html".into()))
        .title("Yurin")
        .visible(false)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .inner_size(LARGURA, ALTURA)
        .build()?;
    Ok(())
}

pub fn abrir(app: &AppHandle) {
    let Some(teclado) = app.get_webview_window(ROTULO) else { return };
    if ABERTO.swap(true, Ordering::SeqCst) {
        return;
    }
    let antes = entrada::janela_da_frente();
    // Centralizado na parte de baixo do monitor da janela principal.
    if let Some(monitor) = app.get_webview_window("main").and_then(|j| j.current_monitor().ok().flatten()) {
        let escala = monitor.scale_factor();
        let (pos, tam) = (monitor.position(), monitor.size());
        let largura = (LARGURA * escala).min(tam.width as f64) as u32;
        let altura = (ALTURA * escala).min(tam.height as f64) as u32;
        let x = pos.x + (tam.width.saturating_sub(largura) / 2) as i32;
        let y = pos.y + tam.height as i32 - altura as i32 - (MARGEM * escala) as i32;
        let _ = teclado.set_size(PhysicalSize::new(largura, altura));
        let _ = teclado.set_position(PhysicalPosition::new(x, y.max(pos.y)));
    } else {
        let _ = teclado.set_size(LogicalSize::new(LARGURA, ALTURA));
    }
    let _ = tauri::Emitter::emit_to(app, ROTULO, EVENTO_ABERTO, ());
    let _ = teclado.show();
    let _ = teclado.set_always_on_top(true);
    // A janela não é focável; se mesmo assim o Windows a puser na frente, devolve o foco.
    if entrada::janela_da_frente() != antes {
        entrada::focar(antes);
    }
}

pub fn fechar(app: &AppHandle) {
    if !ABERTO.swap(false, Ordering::SeqCst) {
        return;
    }
    if let Some(teclado) = app.get_webview_window(ROTULO) {
        let _ = teclado.hide();
    }
}

/// Botão Select: fecha se aberto; abre só com o Yurin ou um app de mouse virtual na frente (num jogo
/// ou app que lê o controle sozinho, o Select é dele).
pub fn alternar_pelo_controle(app: &AppHandle) {
    if crate::menu::aberto() {
        return;
    }
    if aberto() {
        fechar(app);
    } else if matches!(entrada::modo(app), Modo::Interface | Modo::Mouse) {
        abrir(app);
    }
}

/// Fecha o menu rápido (devolvendo o foco ao que estava na frente) e abre o teclado sobre essa janela.
#[tauri::command]
pub fn abrir_teclado(app: AppHandle) {
    crate::menu::fechar(&app, true);
    abrir(&app);
}

#[tauri::command]
pub fn fechar_teclado(app: AppHandle) {
    fechar(&app);
}

/// Digita o texto na janela da frente.
#[tauri::command]
pub fn digitar(texto: String) {
    entrada::digitar_texto(&texto);
}

/// Teclas que não são caracteres.
#[tauri::command]
pub fn tecla_especial(tecla: String) -> Result<(), String> {
    let vk = vk_especial(&tecla).ok_or_else(|| "tecla-desconhecida".to_string())?;
    entrada::tocar_tecla(vk);
    Ok(())
}

fn vk_especial(tecla: &str) -> Option<u16> {
    Some(match tecla {
        "apagar" => 0x08,
        "tab" => 0x09,
        "enter" => 0x0D,
        "esquerda" => 0x25,
        "direita" => 0x27,
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn teclas_especiais() {
        assert_eq!(vk_especial("apagar"), Some(0x08));
        assert_eq!(vk_especial("enter"), Some(0x0D));
        assert_eq!(vk_especial("direita"), Some(0x27));
        assert_eq!(vk_especial("x"), None);
    }
}
