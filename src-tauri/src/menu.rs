//! Menu rápido: janela `menu` transparente e sempre no topo, aberta pelo botão Guia (ou F1 no Yurin)
//! sobre qualquer janela, sem injeção em processos. Enquanto aberta, o controle vai só para ela; ao
//! fechar, o foco volta para a janela que estava na frente (o jogo, um app ou o próprio Yurin). Segurar o
//! Guia abre a mesma janela na tela do seletor de janelas (como o Alt+Tab).

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub const ROTULO: &str = "menu";
/// Avisa a UI do menu para recarregar a sessão e pôr o foco no primeiro item.
const EVENTO_ABERTO: &str = "menu-rapido-aberto";

/// Tela em que o menu abre: o menu rápido ou o seletor de janelas.
#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Tela {
    Menu,
    Janelas,
}

static ABERTO: AtomicBool = AtomicBool::new(false);
/// HWND da janela que estava na frente quando o menu abriu.
static ANTERIOR: AtomicIsize = AtomicIsize::new(0);

/// HWND da janela que estava na frente quando o menu abriu (0 se nenhuma).
pub fn anterior() -> isize {
    ANTERIOR.load(Ordering::SeqCst)
}

pub fn aberto() -> bool {
    ABERTO.load(Ordering::SeqCst)
}

/// Cria a janela escondida na inicialização, para abrir sem atraso.
pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    let janela = WebviewWindowBuilder::new(app, ROTULO, WebviewUrl::App("index.html".into()))
        .title("Yurin")
        .visible(false)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .build()?;
    // Trocar de janela por fora (Alt+Tab, clique em outra) fecha o menu sem mexer no foco.
    let app = app.clone();
    janela.on_window_event(move |evento| {
        if let WindowEvent::Focused(false) = evento {
            fechar(&app, false);
        }
    });
    Ok(())
}

pub fn abrir(app: &AppHandle, tela: Tela) {
    let Some(menu) = app.get_webview_window(ROTULO) else { return };
    if ABERTO.swap(true, Ordering::SeqCst) {
        return;
    }
    // O menu pega o foco; o teclado virtual não faria sentido sobre ele.
    crate::teclado::fechar(app);
    ANTERIOR.store(janela_da_frente(), Ordering::SeqCst);
    // Cobre o monitor da janela principal.
    if let Some(monitor) = app.get_webview_window("main").and_then(|j| j.current_monitor().ok().flatten()) {
        let _ = menu.set_position(*monitor.position());
        let _ = menu.set_size(*monitor.size());
    }
    let _ = app.emit_to(ROTULO, EVENTO_ABERTO, tela);
    let _ = menu.show();
    let _ = menu.set_always_on_top(true);
    let _ = menu.set_focus();
}

/// Esconde o menu. `devolver_foco` põe na frente a janela que estava lá antes de abrir.
pub fn fechar(app: &AppHandle, devolver_foco: bool) {
    if !ABERTO.swap(false, Ordering::SeqCst) {
        return;
    }
    if let Some(menu) = app.get_webview_window(ROTULO) {
        let _ = menu.hide();
    }
    if devolver_foco {
        focar(ANTERIOR.load(Ordering::SeqCst));
    }
}

#[tauri::command]
pub fn abrir_menu_rapido(app: AppHandle) {
    abrir(&app, Tela::Menu);
}

/// Fecha o menu e põe na frente a janela escolhida no seletor (0 é o Yurin).
#[tauri::command]
pub fn alternar_para_janela(app: AppHandle, id: isize) {
    if id == 0 {
        crate::trazer_janela(&app);
        return;
    }
    fechar(&app, false);
    crate::entrada::focar(id);
}

/// Fecha o menu e volta para o que estava na frente.
#[tauri::command]
pub fn fechar_menu_rapido(app: AppHandle) {
    fechar(&app, true);
}

/// Fecha o menu e traz a janela principal do Yurin.
#[tauri::command]
pub fn ir_para_yurin(app: AppHandle) {
    crate::trazer_janela(&app);
}

#[cfg(windows)]
fn janela_da_frente() -> isize {
    // SAFETY: sem argumentos; devolve nulo se não houver janela na frente.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() as isize }
}

#[cfg(windows)]
fn focar(janela: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IsWindow, SetForegroundWindow};
    if janela == 0 {
        return;
    }
    let hwnd = janela as windows_sys::Win32::Foundation::HWND;
    // SAFETY: IsWindow aceita qualquer valor; só pede o foco se a janela ainda existe.
    unsafe {
        if IsWindow(hwnd) != 0 {
            SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(not(windows))]
fn janela_da_frente() -> isize {
    0
}

#[cfg(not(windows))]
fn focar(_janela: isize) {}
