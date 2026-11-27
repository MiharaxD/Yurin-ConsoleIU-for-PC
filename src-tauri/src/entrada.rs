//! Modos de entrada e mouse virtual. A thread do controle pergunta, a cada volta, qual janela está na
//! frente e decide o destino:
//! - **Interface:** uma janela do próprio Yurin (o controle vai à UI, como antes).
//! - **Jogo:** processo dentro da pasta da partida em andamento; nada é traduzido.
//! - **Mouse:** app externo com o perfil "mouse virtual"; o controle vira mouse e teclado por
//!   `SendInput` (entrada simulada do Windows, sem injeção em processos).
//! - **Nenhum:** qualquer outra janela; o controle fica com o app (que pode ler o controle sozinho).
//!
//! O perfil fica na tabela `perfis_controle`, por executável. Sem linha, apps adicionados ao Yurin usam o
//! mouse virtual e o resto fica em "Nenhum" (um jogo aberto fora do Yurin não leva cliques fantasmas).

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::biblioteca::{erro, sessao, Banco};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modo {
    Interface,
    Jogo,
    Mouse,
    Nenhum,
}

pub const PERFIL_MOUSE: &str = "mouse";
pub const PERFIL_NENHUM: &str = "nenhum";

/// Recalcula o modo mesmo sem trocar de janela (a partida pode começar com a mesma janela na frente).
const REVISAR_A_CADA: Duration = Duration::from_secs(2);

/// Sobe quando um perfil muda, para a thread do controle descartar o modo guardado.
static GERACAO: AtomicU32 = AtomicU32::new(0);

struct Cache {
    janela: isize,
    geracao: u32,
    quando: Instant,
    modo: Modo,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

/// Modo da janela da frente (barato: só recalcula ao trocar de janela, de perfil ou a cada 2 s).
pub fn modo(app: &AppHandle) -> Modo {
    let janela = so::janela_da_frente();
    let geracao = GERACAO.load(Ordering::SeqCst);
    let Ok(mut cache) = CACHE.lock() else { return Modo::Nenhum };
    if let Some(c) = cache.as_ref() {
        if c.janela == janela && c.geracao == geracao && c.quando.elapsed() < REVISAR_A_CADA {
            return c.modo;
        }
    }
    let modo = calcular(app, janela);
    *cache = Some(Cache { janela, geracao, quando: Instant::now(), modo });
    modo
}

fn calcular(app: &AppHandle, janela: isize) -> Modo {
    let Some((pid, exe)) = so::processo_da_janela(janela) else { return Modo::Nenhum };
    if pid == std::process::id() {
        return Modo::Interface;
    }
    if sessao::em_jogo(&exe) {
        return Modo::Jogo;
    }
    let perfil = app
        .try_state::<Banco>()
        .and_then(|b| b.conn().ok().map(|c| perfil_do_exe(&c, &exe)))
        .unwrap_or_else(|| PERFIL_NENHUM.to_string());
    if perfil == PERFIL_MOUSE { Modo::Mouse } else { Modo::Nenhum }
}

fn chave_do_exe(exe: &Path) -> String {
    exe.to_string_lossy().to_lowercase()
}

/// Perfil gravado para o executável ou, sem perfil, o padrão (mouse para apps do Yurin).
pub fn perfil_do_exe(conn: &Connection, exe: &Path) -> String {
    let chave = chave_do_exe(exe);
    let gravado: Option<String> = conn
        .query_row("SELECT perfil FROM perfis_controle WHERE exe = ?1", params![chave], |r| r.get(0))
        .optional()
        .ok()
        .flatten();
    if let Some(perfil) = gravado {
        return perfil;
    }
    let eh_app: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM jogos WHERE loja = 'app' AND lower(iniciar) = ?1)", params![chave], |r| r.get(0))
        .unwrap_or(false);
    if eh_app { PERFIL_MOUSE } else { PERFIL_NENHUM }.to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PerfilJanela {
    /// Nome do executável sem extensão, para a UI mostrar.
    nome: String,
    mouse_virtual: bool,
}

/// Janela que estava na frente quando o menu rápido abriu, se for um app externo (não o Yurin nem o jogo).
fn exe_anterior() -> Option<PathBuf> {
    let (pid, exe) = so::processo_da_janela(crate::menu::anterior())?;
    (pid != std::process::id() && !sessao::em_jogo(&exe)).then_some(exe)
}

/// Perfil do app que estava na frente quando o menu rápido abriu; `None` se era o Yurin ou o jogo.
#[tauri::command]
pub fn perfil_da_janela(banco: tauri::State<'_, Banco>) -> Result<Option<PerfilJanela>, String> {
    let Some(exe) = exe_anterior() else { return Ok(None) };
    let perfil = perfil_do_exe(&*banco.conn()?, &exe);
    let nome = exe.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Some(PerfilJanela { nome, mouse_virtual: perfil == PERFIL_MOUSE }))
}

/// Dá o perfil "mouse virtual" ao executável se ele ainda não tiver um (o Brave, ao abrir pela aba Web).
pub fn garantir_perfil_mouse(conn: &Connection, exe: &Path) {
    let gravou = conn
        .execute("INSERT OR IGNORE INTO perfis_controle (exe, perfil) VALUES (?1, ?2)", params![chave_do_exe(exe), PERFIL_MOUSE])
        .unwrap_or(0);
    if gravou > 0 {
        GERACAO.fetch_add(1, Ordering::SeqCst);
    }
}

/// Grava o perfil escolhido (mouse virtual ligado ou não) para o executável.
fn gravar_perfil(conn: &Connection, exe: &Path, ligado: bool) -> Result<(), String> {
    let perfil = if ligado { PERFIL_MOUSE } else { PERFIL_NENHUM };
    conn.execute(
        "INSERT INTO perfis_controle (exe, perfil) VALUES (?1, ?2) ON CONFLICT(exe) DO UPDATE SET perfil = excluded.perfil",
        params![chave_do_exe(exe), perfil],
    )
    .map_err(erro)?;
    GERACAO.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

/// Liga ou desliga o mouse virtual no app que estava na frente quando o menu rápido abriu.
#[tauri::command]
pub fn definir_mouse_virtual(banco: tauri::State<'_, Banco>, ligado: bool) -> Result<(), String> {
    let exe = exe_anterior().ok_or_else(|| "sem-app".to_string())?;
    gravar_perfil(&*banco.conn()?, &exe, ligado)
}

fn exe_absoluto(caminho: &str) -> Result<PathBuf, String> {
    let exe = PathBuf::from(caminho);
    if exe.is_absolute() { Ok(exe) } else { Err("caminho-invalido".into()) }
}

/// Se o executável de um app da Biblioteca usa o mouse virtual (página do app).
#[tauri::command]
pub fn mouse_virtual_do_exe(banco: tauri::State<'_, Banco>, caminho: String) -> Result<bool, String> {
    Ok(perfil_do_exe(&*banco.conn()?, &exe_absoluto(&caminho)?) == PERFIL_MOUSE)
}

/// Liga ou desliga o mouse virtual de um executável pela página do app.
#[tauri::command]
pub fn definir_mouse_virtual_do_exe(banco: tauri::State<'_, Banco>, caminho: String, ligado: bool) -> Result<(), String> {
    gravar_perfil(&*banco.conn()?, &exe_absoluto(&caminho)?, ligado)
}

// ---------- Teclas para o teclado virtual e o menu rápido ----------

pub fn janela_da_frente() -> isize {
    so::janela_da_frente()
}

/// Põe a janela na frente (restaurando se minimizada), se ainda existir.
pub fn focar(janela: isize) {
    so::focar(janela);
}

/// Janela principal mais à frente do executável (ex.: o Brave), se houver.
pub fn janela_do_exe(exe: &Path) -> Option<isize> {
    so::janela_do_exe(exe)
}

pub fn tela_cheia(janela: isize) -> bool {
    so::tela_cheia(janela)
}

/// Chamar antes de abrir um programa que deve vir para a frente.
pub fn permitir_foco() {
    so::permitir_foco();
}

/// Espera (até ~15 s) a janela do executável aparecer, traz para a frente e, se pedido, a deixa em
/// tela cheia. Roda numa thread própria; desiste calada se a janela não vier (ex.: o exe é um launcher).
pub fn trazer_quando_abrir(exe: PathBuf, tela_cheia: impl Fn(isize) + Send + 'static) {
    std::thread::spawn(move || {
        for _ in 0..60 {
            std::thread::sleep(Duration::from_millis(250));
            if so::janela_do_exe(&exe).is_none() {
                continue;
            }
            // Dá tempo de a janela (ou a aba nova) terminar de abrir antes de mexer nela.
            std::thread::sleep(Duration::from_millis(400));
            let Some(janela) = so::janela_do_exe(&exe) else { continue };
            so::focar(janela);
            tela_cheia(janela);
            return;
        }
    });
}

/// Tela cheia sem borda para apps abertos pelo Yurin.
pub fn cobrir_monitor(janela: isize) {
    so::cobrir_monitor(janela);
}

/// Janela aberta para o seletor de janelas. `id` 0 é a janela principal do Yurin.
#[derive(Serialize)]
pub struct JanelaAberta {
    id: isize,
    titulo: String,
    /// Nome do executável sem extensão.
    app: String,
}

/// Janelas que o Alt+Tab mostraria, da mais à frente para a mais atrás; as do Yurin viram uma só
/// (id 0), sem o menu rápido e o teclado virtual.
#[tauri::command]
pub fn listar_janelas() -> Vec<JanelaAberta> {
    let proprio = std::process::id();
    let mut lista = Vec::new();
    let mut tem_yurin = false;
    for janela in so::janelas_abertas() {
        let Some((pid, exe)) = so::processo_da_janela(janela) else { continue };
        if pid == proprio {
            if !std::mem::replace(&mut tem_yurin, true) {
                lista.push(JanelaAberta { id: 0, titulo: "Yurin".into(), app: "Yurin".into() });
            }
            continue;
        }
        let app = exe.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        lista.push(JanelaAberta { id: janela, titulo: so::titulo(janela), app });
    }
    lista
}

/// Fecha (como o X) a janela externa que estava na frente quando o menu rápido abriu.
#[tauri::command]
pub fn fechar_janela_anterior() -> Result<(), String> {
    exe_anterior().ok_or_else(|| "sem-janela".to_string())?;
    so::fechar(crate::menu::anterior());
    Ok(())
}

/// Digita o texto na janela da frente como caracteres Unicode (independe do layout do teclado).
pub fn digitar_texto(texto: &str) {
    so::digitar(&unidades(texto));
}

/// Aperta e solta uma tecla virtual (Backspace, Enter, setas).
pub fn tocar_tecla(vk: u16) {
    so::tocar(vk);
}

/// Texto → unidades UTF-16 (o SendInput Unicode manda pares substitutos separados). Quebras de linha
/// viram Enter, que é o que os campos de texto esperam.
fn unidades(texto: &str) -> Vec<u16> {
    texto.replace("\r\n", "\n").encode_utf16().collect()
}

// ---------- Mouse virtual ----------

/// Botões físicos que o mouse virtual usa (por posição, como o SDL nomeia).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fisico {
    Confirmar,
    Voltar,
    Oeste,
    Norte,
    Lb,
    Rb,
    Start,
    Cima,
    Baixo,
    Esquerda,
    Direita,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Acao {
    CliqueEsquerdo,
    CliqueDireito,
    /// Teclas apertadas em ordem e soltas na ordem inversa (atalhos com Ctrl/Shift).
    Teclas(&'static [u16]),
}

const VK_TAB: u16 = 0x09;
const VK_ENTER: u16 = 0x0D;
const VK_SHIFT: u16 = 0x10;
const VK_CTRL: u16 = 0x11;
const VK_ESQUERDA: u16 = 0x25;
const VK_CIMA: u16 = 0x26;
const VK_DIREITA: u16 = 0x27;
const VK_BAIXO: u16 = 0x28;
const VK_L: u16 = 0x4C;
const VK_NAVEGADOR_VOLTAR: u16 = 0xA6;

/// Perfil "mouse virtual": A clica, X clique direito, B volta, Y vai à barra de endereço, LB/RB trocam
/// de aba, Start confirma e o direcional vira setas. Analógico esquerdo move o cursor; o direito rola.
fn acao(botao: Fisico) -> Acao {
    match botao {
        Fisico::Confirmar => Acao::CliqueEsquerdo,
        Fisico::Oeste => Acao::CliqueDireito,
        Fisico::Voltar => Acao::Teclas(&[VK_NAVEGADOR_VOLTAR]),
        Fisico::Norte => Acao::Teclas(&[VK_CTRL, VK_L]),
        Fisico::Lb => Acao::Teclas(&[VK_CTRL, VK_SHIFT, VK_TAB]),
        Fisico::Rb => Acao::Teclas(&[VK_CTRL, VK_TAB]),
        Fisico::Start => Acao::Teclas(&[VK_ENTER]),
        Fisico::Cima => Acao::Teclas(&[VK_CIMA]),
        Fisico::Baixo => Acao::Teclas(&[VK_BAIXO]),
        Fisico::Esquerda => Acao::Teclas(&[VK_ESQUERDA]),
        Fisico::Direita => Acao::Teclas(&[VK_DIREITA]),
    }
}

/// Velocidade máxima do cursor (pixels por segundo) e da rolagem (entalhes da roda por segundo).
const CURSOR_PX_S: f64 = 1600.0;
const ROLAGEM_ENTALHES_S: f64 = 12.0;
const ROLAGEM_POR_ENTALHE: f64 = 120.0;
const ZONA_MORTA_CURSOR: f64 = 0.15;
const ZONA_MORTA_ROLAGEM: f64 = 0.25;

/// Analógico → vetor de -1 a 1 com zona morta radial e curva quadrática (precisão perto do centro).
fn curva(x: i16, y: i16, zona_morta: f64) -> (f64, f64) {
    let (x, y) = (x as f64 / i16::MAX as f64, y as f64 / i16::MAX as f64);
    let m = (x * x + y * y).sqrt();
    if m <= zona_morta {
        return (0.0, 0.0);
    }
    let fator = ((m.min(1.0) - zona_morta) / (1.0 - zona_morta)).powi(2) / m;
    (x * fator, y * fator)
}

#[derive(Default)]
pub struct MouseVirtual {
    resto: (f64, f64),
    resto_roda: (f64, f64),
    apertados: Vec<Fisico>,
}

impl MouseVirtual {
    pub fn botao(&mut self, botao: Fisico, pressionado: bool) {
        if pressionado == self.apertados.contains(&botao) {
            return;
        }
        if pressionado {
            self.apertados.push(botao);
        } else {
            self.apertados.retain(|b| *b != botao);
        }
        so::executar(acao(botao), pressionado);
    }

    /// Solta o que estiver apertado (saiu do modo mouse com botão seguro).
    pub fn soltar_tudo(&mut self) {
        for botao in std::mem::take(&mut self.apertados) {
            so::executar(acao(botao), false);
        }
        self.resto = (0.0, 0.0);
        self.resto_roda = (0.0, 0.0);
    }

    /// Move o cursor e rola pelo tempo passado desde a última volta.
    pub fn avancar(&mut self, dt: Duration, esquerdo: (i16, i16), direito: (i16, i16)) {
        let dt = dt.as_secs_f64().min(0.1);
        let (cx, cy) = curva(esquerdo.0, esquerdo.1, ZONA_MORTA_CURSOR);
        self.resto.0 += cx * CURSOR_PX_S * dt;
        self.resto.1 += cy * CURSOR_PX_S * dt;
        let (dx, dy) = (self.resto.0.trunc(), self.resto.1.trunc());
        if dx != 0.0 || dy != 0.0 {
            self.resto.0 -= dx;
            self.resto.1 -= dy;
            so::mover(dx as i32, dy as i32);
        }

        let (rx, ry) = curva(direito.0, direito.1, ZONA_MORTA_ROLAGEM);
        let unidades = ROLAGEM_ENTALHES_S * ROLAGEM_POR_ENTALHE * dt;
        // No SDL, Y positivo é para baixo; na roda, positivo rola para cima.
        self.resto_roda.0 += rx * unidades;
        self.resto_roda.1 -= ry * unidades;
        let (h, v) = (self.resto_roda.0.trunc(), self.resto_roda.1.trunc());
        if h != 0.0 || v != 0.0 {
            self.resto_roda.0 -= h;
            self.resto_roda.1 -= v;
            so::rolar(v as i32, h as i32);
        }
        if rx == 0.0 && ry == 0.0 {
            self.resto_roda = (0.0, 0.0);
        }
    }
}

#[cfg(windows)]
mod so {
    use super::Acao;
    use std::path::PathBuf;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    pub fn janela_da_frente() -> isize {
        // SAFETY: sem argumentos; devolve nulo se não houver janela na frente.
        unsafe { GetForegroundWindow() as isize }
    }

    /// Processo dono da janela e caminho do executável.
    pub fn processo_da_janela(janela: isize) -> Option<(u32, PathBuf)> {
        if janela == 0 {
            return None;
        }
        let mut pid = 0u32;
        // SAFETY: `pid` é um u32 válido; HWND inválido só devolve 0.
        unsafe { GetWindowThreadProcessId(janela as HWND, &mut pid) };
        if pid == 0 {
            return None;
        }
        // SAFETY: handle aberto e fechado aqui; o buffer tem o tamanho informado.
        unsafe {
            let processo = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if processo.is_null() {
                return None;
            }
            let mut buffer = [0u16; 1024];
            let mut tamanho = buffer.len() as u32;
            let ok = QueryFullProcessImageNameW(processo, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut tamanho);
            CloseHandle(processo);
            (ok != 0).then(|| (pid, PathBuf::from(String::from_utf16_lossy(&buffer[..tamanho as usize]))))
        }
    }

    fn enviar(entradas: &[INPUT]) {
        // SAFETY: slice de INPUT válidos, com o tamanho da estrutura.
        unsafe { SendInput(entradas.len() as u32, entradas.as_ptr(), size_of::<INPUT>() as i32) };
    }

    fn mouse(dx: i32, dy: i32, dados: i32, flags: MOUSE_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT { dx, dy, mouseData: dados as u32, dwFlags: flags, time: 0, dwExtraInfo: 0 },
            },
        }
    }

    fn tecla(vk: u16, solta: bool) -> INPUT {
        // Setas precisam da flag de tecla estendida (senão viram as do teclado numérico).
        let estendida = matches!(vk, 0x25..=0x28);
        let mut flags = if estendida { KEYEVENTF_EXTENDEDKEY } else { 0 };
        if solta {
            flags |= KEYEVENTF_KEYUP;
        }
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
        }
    }

    pub fn mover(dx: i32, dy: i32) {
        enviar(&[mouse(dx, dy, 0, MOUSEEVENTF_MOVE)]);
    }

    pub fn focar(janela: isize) {
        use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            BringWindowToTop, IsIconic, IsWindow, SetForegroundWindow, ShowWindow, SW_RESTORE,
        };
        if janela == 0 {
            return;
        }
        let hwnd = janela as HWND;
        // SAFETY: IsWindow aceita qualquer valor; só mexe na janela se ela ainda existe. Os ids de thread
        // vêm do próprio Windows e o AttachThreadInput é desfeito no fim.
        unsafe {
            if IsWindow(hwnd) == 0 {
                return;
            }
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            if SetForegroundWindow(hwnd) != 0 && GetForegroundWindow() == hwnd {
                return;
            }
            // O Windows nega o foco quando a última entrada não foi do Yurin (o controle lido pelo SDL
            // não conta como entrada). Um Alt simulado e a fila de entrada da janela da frente liberam.
            let frente = GetForegroundWindow();
            let thread_frente = GetWindowThreadProcessId(frente, std::ptr::null_mut());
            let minha = GetCurrentThreadId();
            let anexou = thread_frente != 0 && thread_frente != minha && AttachThreadInput(minha, thread_frente, 1) != 0;
            enviar(&[tecla(VK_MENU, false), tecla(VK_MENU, true)]);
            BringWindowToTop(hwnd);
            SetForegroundWindow(hwnd);
            if anexou {
                AttachThreadInput(minha, thread_frente, 0);
            }
        }
    }

    /// Faz a janela cobrir o monitor em que está (tela cheia sem borda, como o próprio Yurin).
    pub fn cobrir_monitor(janela: isize) {
        use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            IsZoomed, SetWindowPos, ShowWindow, HWND_TOP, SWP_NOOWNERZORDER, SWP_SHOWWINDOW, SW_RESTORE,
        };
        let hwnd = janela as HWND;
        // SAFETY: estrutura local com o tamanho informado; HWND inválido só faz as chamadas falharem.
        unsafe {
            if IsZoomed(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
                return;
            }
            let m = info.rcMonitor;
            SetWindowPos(hwnd, HWND_TOP, m.left, m.top, m.right - m.left, m.bottom - m.top, SWP_NOOWNERZORDER | SWP_SHOWWINDOW);
        }
    }

    /// Pede para a janela fechar (como o X dela): o app pode perguntar antes de salvar.
    pub fn fechar(janela: isize) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
        // SAFETY: só posta uma mensagem; HWND inválido faz a chamada falhar.
        unsafe { PostMessageW(janela as HWND, WM_CLOSE, 0, 0) };
    }

    /// Deixa o próximo processo aberto pelo Yurin trazer a própria janela para a frente.
    pub fn permitir_foco() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, ASFW_ANY};
        // SAFETY: sem ponteiros; só falha se o Yurin não tiver o direito de dar o foco.
        unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    }

    struct Busca {
        exe: String,
        achada: isize,
    }

    unsafe extern "system" fn testar_janela(janela: HWND, dados: isize) -> i32 {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindow, GetWindowTextLengthW, IsWindowVisible, GW_OWNER};
        // SAFETY: `dados` é o &mut Busca passado por `janela_do_exe`, vivo durante o EnumWindows.
        let busca = unsafe { &mut *(dados as *mut Busca) };
        // SAFETY: HWND vindo do próprio EnumWindows.
        let principal = unsafe {
            IsWindowVisible(janela) != 0 && GetWindow(janela, GW_OWNER).is_null() && GetWindowTextLengthW(janela) > 0
        };
        if principal && processo_da_janela(janela as isize).is_some_and(|(_, exe)| exe.to_string_lossy().to_lowercase() == busca.exe) {
            busca.achada = janela as isize;
            return 0; // a primeira na ordem de empilhamento é a mais à frente
        }
        1
    }

    unsafe extern "system" fn juntar_janela(janela: HWND, dados: isize) -> i32 {
        use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetClassNameW, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW, IsWindowVisible, GWL_EXSTYLE, GW_OWNER,
            WS_EX_TOOLWINDOW,
        };
        // SAFETY: `dados` é o &mut Vec passado por `janelas_abertas`, vivo durante o EnumWindows.
        let lista = unsafe { &mut *(dados as *mut Vec<isize>) };
        // SAFETY: HWND vindo do próprio EnumWindows; os buffers têm o tamanho informado.
        let entra = unsafe {
            let mut oculta = 0u32;
            DwmGetWindowAttribute(janela, DWMWA_CLOAKED as u32, (&mut oculta as *mut u32).cast(), 4);
            let mut classe = [0u16; 32];
            let n = GetClassNameW(janela, classe.as_mut_ptr(), classe.len() as i32).max(0) as usize;
            IsWindowVisible(janela) != 0
                && GetWindow(janela, GW_OWNER).is_null()
                && GetWindowTextLengthW(janela) > 0
                && GetWindowLongPtrW(janela, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW == 0
                && oculta == 0
                && String::from_utf16_lossy(&classe[..n]) != "Progman"
        };
        if entra {
            lista.push(janela as isize);
        }
        1
    }

    /// Janelas de app (como no Alt+Tab), na ordem de empilhamento.
    pub fn janelas_abertas() -> Vec<isize> {
        use windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows;
        let mut lista: Vec<isize> = Vec::new();
        // SAFETY: o callback só usa `lista` enquanto o EnumWindows roda.
        unsafe { EnumWindows(Some(juntar_janela), &mut lista as *mut Vec<isize> as isize) };
        lista
    }

    pub fn titulo(janela: isize) -> String {
        use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowTextW;
        let mut buffer = [0u16; 512];
        // SAFETY: o buffer tem o tamanho informado; HWND inválido devolve 0.
        let n = unsafe { GetWindowTextW(janela as HWND, buffer.as_mut_ptr(), buffer.len() as i32) }.max(0) as usize;
        String::from_utf16_lossy(&buffer[..n])
    }

    /// Janela principal visível mais à frente do executável, se houver.
    pub fn janela_do_exe(exe: &std::path::Path) -> Option<isize> {
        use windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows;
        let mut busca = Busca { exe: exe.to_string_lossy().to_lowercase(), achada: 0 };
        // SAFETY: o callback só usa `busca` enquanto o EnumWindows roda.
        unsafe { EnumWindows(Some(testar_janela), &mut busca as *mut Busca as isize) };
        (busca.achada != 0).then_some(busca.achada)
    }

    /// Se a janela cobre o monitor inteiro em que está.
    pub fn tela_cheia(janela: isize) -> bool {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
        use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
        // SAFETY: estruturas locais com o tamanho informado; HWND inválido só faz as chamadas falharem.
        unsafe {
            let mut janela_rect: RECT = std::mem::zeroed();
            if GetWindowRect(janela as HWND, &mut janela_rect) == 0 {
                return false;
            }
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            let monitor = MonitorFromWindow(janela as HWND, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(monitor, &mut info) == 0 {
                return false;
            }
            let m = info.rcMonitor;
            janela_rect.left <= m.left && janela_rect.top <= m.top && janela_rect.right >= m.right && janela_rect.bottom >= m.bottom
        }
    }

    pub fn tocar(vk: u16) {
        enviar(&[tecla(vk, false), tecla(vk, true)]);
    }

    pub fn digitar(unidades: &[u16]) {
        let mut entradas = Vec::with_capacity(unidades.len() * 2);
        for &u in unidades {
            if u == '\n' as u16 {
                entradas.extend([tecla(0x0D, false), tecla(0x0D, true)]);
                continue;
            }
            for solta in [false, true] {
                let flags = KEYEVENTF_UNICODE | if solta { KEYEVENTF_KEYUP } else { 0 };
                entradas.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: 0, wScan: u, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
                });
            }
        }
        if !entradas.is_empty() {
            enviar(&entradas);
        }
    }

    pub fn rolar(vertical: i32, horizontal: i32) {
        let mut entradas = Vec::with_capacity(2);
        if vertical != 0 {
            entradas.push(mouse(0, 0, vertical, MOUSEEVENTF_WHEEL));
        }
        if horizontal != 0 {
            entradas.push(mouse(0, 0, horizontal, MOUSEEVENTF_HWHEEL));
        }
        enviar(&entradas);
    }

    pub fn executar(acao: Acao, pressionado: bool) {
        match acao {
            Acao::CliqueEsquerdo => {
                enviar(&[mouse(0, 0, 0, if pressionado { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP })])
            }
            Acao::CliqueDireito => {
                enviar(&[mouse(0, 0, 0, if pressionado { MOUSEEVENTF_RIGHTDOWN } else { MOUSEEVENTF_RIGHTUP })])
            }
            Acao::Teclas(teclas) => {
                let entradas: Vec<INPUT> = if pressionado {
                    teclas.iter().map(|&vk| tecla(vk, false)).collect()
                } else {
                    teclas.iter().rev().map(|&vk| tecla(vk, true)).collect()
                };
                enviar(&entradas);
            }
        }
    }
}

#[cfg(not(windows))]
mod so {
    use super::Acao;
    use std::path::PathBuf;
    pub fn janela_da_frente() -> isize {
        0
    }
    pub fn processo_da_janela(_janela: isize) -> Option<(u32, PathBuf)> {
        None
    }
    pub fn janela_do_exe(_exe: &std::path::Path) -> Option<isize> {
        None
    }
    pub fn janelas_abertas() -> Vec<isize> {
        Vec::new()
    }
    pub fn titulo(_janela: isize) -> String {
        String::new()
    }
    pub fn tela_cheia(_janela: isize) -> bool {
        false
    }
    pub fn permitir_foco() {}
    pub fn cobrir_monitor(_janela: isize) {}
    pub fn fechar(_janela: isize) {}
    pub fn mover(_dx: i32, _dy: i32) {}
    pub fn focar(_janela: isize) {}
    pub fn tocar(_vk: u16) {}
    pub fn digitar(_unidades: &[u16]) {}
    pub fn rolar(_vertical: i32, _horizontal: i32) {}
    pub fn executar(_acao: Acao, _pressionado: bool) {}
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn curva_com_zona_morta() {
        assert_eq!(curva(0, 0, ZONA_MORTA_CURSOR), (0.0, 0.0));
        assert_eq!(curva(i16::MAX / 10, 0, ZONA_MORTA_CURSOR), (0.0, 0.0));
        let (x, y) = curva(i16::MAX, 0, ZONA_MORTA_CURSOR);
        assert!((x - 1.0).abs() < 1e-9 && y == 0.0);
        let (meio, _) = curva(i16::MAX / 2, 0, ZONA_MORTA_CURSOR);
        assert!(meio > 0.0 && meio < 0.25, "metade da inclinação anda bem menos que metade: {meio}");
        let (_, cima) = curva(0, -i16::MAX, ZONA_MORTA_CURSOR);
        assert!(cima < -0.99);
    }

    #[test]
    fn atalhos_do_perfil_mouse() {
        assert_eq!(acao(Fisico::Confirmar), Acao::CliqueEsquerdo);
        assert_eq!(acao(Fisico::Oeste), Acao::CliqueDireito);
        assert_eq!(acao(Fisico::Rb), Acao::Teclas(&[VK_CTRL, VK_TAB]));
        assert_eq!(acao(Fisico::Lb), Acao::Teclas(&[VK_CTRL, VK_SHIFT, VK_TAB]));
    }

    #[test]
    fn texto_em_utf16() {
        assert_eq!(unidades("ç"), vec![0xE7]);
        assert_eq!(unidades("😀"), vec![0xD83D, 0xDE00]);
        assert_eq!(unidades("a\r\nb"), vec![0x61, 0x0A, 0x62]);
    }

    #[test]
    fn perfil_padrao_e_gravado() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE jogos (loja TEXT, iniciar TEXT);
             CREATE TABLE perfis_controle (exe TEXT PRIMARY KEY, perfil TEXT NOT NULL);
             INSERT INTO jogos VALUES ('app', 'C:\\Apps\\Kodi\\kodi.exe');",
        )
        .unwrap();
        assert_eq!(perfil_do_exe(&conn, Path::new(r"c:\apps\kodi\KODI.exe")), PERFIL_MOUSE);
        assert_eq!(perfil_do_exe(&conn, Path::new(r"C:\Jogos\x.exe")), PERFIL_NENHUM);
        conn.execute("INSERT INTO perfis_controle VALUES ('c:\\jogos\\x.exe', 'mouse')", []).unwrap();
        assert_eq!(perfil_do_exe(&conn, Path::new(r"C:\Jogos\x.exe")), PERFIL_MOUSE);
        gravar_perfil(&conn, Path::new(r"C:\Apps\Kodi\kodi.exe"), false).unwrap();
        assert_eq!(perfil_do_exe(&conn, Path::new(r"c:\apps\kodi\kodi.exe")), PERFIL_NENHUM);
        assert!(exe_absoluto("kodi.exe").is_err());
    }
}
