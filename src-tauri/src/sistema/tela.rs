//! Tela: resolução, taxa de atualização e HDR de cada monitor. Como no Windows, a troca de modo é
//! provisória: sem confirmação em 15 s (a tela pode ter ficado preta), volta sozinha ao modo salvo.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use windows::core::PCWSTR;
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Graphics::Gdi::*;

use super::de_utf16;

/// Prazo para confirmar um modo novo antes de voltar ao anterior.
pub const PRAZO_CONFIRMAR: Duration = Duration::from_secs(15);

#[derive(Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Modo {
    largura: u32,
    altura: u32,
    hz: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Monitor {
    /// Nome GDI (`\\.\DISPLAY1`), usado nos comandos.
    id: String,
    nome: String,
    principal: bool,
    atual: Modo,
    /// Do maior para o menor (resolução, depois Hz).
    modos: Vec<Modo>,
    hdr_suportado: bool,
    hdr_ligado: bool,
}

struct Pendente {
    token: u64,
    monitor: String,
    modo: DEVMODEW,
}

// SAFETY: DEVMODEW só tem dados simples (sem ponteiros).
unsafe impl Send for Pendente {}

static PENDENTE: Mutex<Option<Pendente>> = Mutex::new(None);
static PROXIMO: AtomicU64 = AtomicU64::new(1);

fn largo(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

fn devmode() -> DEVMODEW {
    DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() }
}

fn modo_de(d: &DEVMODEW) -> Modo {
    Modo { largura: d.dmPelsWidth, altura: d.dmPelsHeight, hz: d.dmDisplayFrequency }
}

/// Modos de 32 bits do monitor, sem repetição.
fn modos_de(nome: &[u16]) -> Vec<(Modo, DEVMODEW)> {
    let mut lista: Vec<(Modo, DEVMODEW)> = Vec::new();
    for i in 0.. {
        let mut d = devmode();
        // SAFETY: `nome` termina em zero; `d` tem o dmSize preenchido.
        if !unsafe { EnumDisplaySettingsW(PCWSTR(nome.as_ptr()), ENUM_DISPLAY_SETTINGS_MODE(i), &mut d) }.as_bool() {
            break;
        }
        let m = modo_de(&d);
        if d.dmBitsPerPel == 32 && !lista.iter().any(|(x, _)| *x == m) {
            lista.push((m, d));
        }
    }
    lista.sort_by(|a, b| b.0.cmp(&a.0));
    lista
}

/// Caminhos ativos do DisplayConfig (monitor ligado a uma saída da placa).
fn caminhos() -> Vec<DISPLAYCONFIG_PATH_INFO> {
    let (mut np, mut nm) = (0u32, 0u32);
    // SAFETY: mede e preenche os buffers com os tamanhos devolvidos pela própria API.
    unsafe {
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm) != ERROR_SUCCESS {
            return Vec::new();
        }
        let mut caminhos = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
        let mut modos = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
        if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut np, caminhos.as_mut_ptr(), &mut nm, modos.as_mut_ptr(), None)
            != ERROR_SUCCESS
        {
            return Vec::new();
        }
        caminhos.truncate(np as usize);
        caminhos
    }
}

fn cabecalho<T>(tipo: DISPLAYCONFIG_DEVICE_INFO_TYPE, adaptador: windows::Win32::Foundation::LUID, id: u32) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
    DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: tipo, size: size_of::<T>() as u32, adapterId: adaptador, id }
}

fn nome_gdi(c: &DISPLAYCONFIG_PATH_INFO) -> String {
    let mut fonte = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
        header: cabecalho::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, c.sourceInfo.adapterId, c.sourceInfo.id),
        ..Default::default()
    };
    // SAFETY: pacote com cabeçalho e tamanho corretos.
    unsafe { DisplayConfigGetDeviceInfo(&mut fonte.header) };
    de_utf16(&fonte.viewGdiDeviceName)
}

fn nome_amigavel(c: &DISPLAYCONFIG_PATH_INFO) -> String {
    let mut alvo = DISPLAYCONFIG_TARGET_DEVICE_NAME {
        header: cabecalho::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, c.targetInfo.adapterId, c.targetInfo.id),
        ..Default::default()
    };
    // SAFETY: pacote com cabeçalho e tamanho corretos.
    unsafe { DisplayConfigGetDeviceInfo(&mut alvo.header) };
    de_utf16(&alvo.monitorFriendlyDeviceName)
}

/// (suportado, ligado) do HDR ("cor avançada") do monitor.
fn hdr(c: &DISPLAYCONFIG_PATH_INFO) -> (bool, bool) {
    let mut info = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO {
        header: cabecalho::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>(DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, c.targetInfo.adapterId, c.targetInfo.id),
        ..Default::default()
    };
    // SAFETY: pacote com cabeçalho e tamanho corretos; o campo `value` é o bitfield da union.
    unsafe {
        if DisplayConfigGetDeviceInfo(&mut info.header) != 0 {
            return (false, false);
        }
        let bits = info.Anonymous.value;
        (bits & 1 != 0, bits & 2 != 0)
    }
}

fn principal(gdi: &str) -> bool {
    let mut d = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    for i in 0.. {
        // SAFETY: `d.cb` preenchido; a enumeração termina devolvendo falso.
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut d, 0) }.as_bool() {
            return false;
        }
        if de_utf16(&d.DeviceName) == gdi {
            return d.StateFlags.contains(DISPLAY_DEVICE_PRIMARY_DEVICE);
        }
    }
    false
}

#[tauri::command]
pub fn monitores() -> Vec<Monitor> {
    let mut lista: Vec<Monitor> = Vec::new();
    for c in caminhos() {
        let id = nome_gdi(&c);
        if id.is_empty() || lista.iter().any(|m| m.id == id) {
            continue;
        }
        let nome16 = largo(&id);
        let mut atual = devmode();
        // SAFETY: `nome16` termina em zero; `atual` tem o dmSize preenchido.
        if !unsafe { EnumDisplaySettingsW(PCWSTR(nome16.as_ptr()), ENUM_CURRENT_SETTINGS, &mut atual) }.as_bool() {
            continue;
        }
        let (hdr_suportado, hdr_ligado) = hdr(&c);
        let nome = nome_amigavel(&c);
        lista.push(Monitor {
            principal: principal(&id),
            nome: if nome.is_empty() { id.clone() } else { nome },
            atual: modo_de(&atual),
            modos: modos_de(&nome16).into_iter().map(|(m, _)| m).collect(),
            hdr_suportado,
            hdr_ligado,
            id,
        });
    }
    lista.sort_by(|a, b| b.principal.cmp(&a.principal));
    lista
}

fn mudar(monitor: &str, modo: Option<&DEVMODEW>, flags: CDS_TYPE) -> Result<(), String> {
    let nome = largo(monitor);
    // SAFETY: nome terminado em zero; modo vindo da própria enumeração do monitor.
    let r = unsafe { ChangeDisplaySettingsExW(PCWSTR(nome.as_ptr()), modo.map(|m| m as *const _), None, flags, None) };
    if r == DISP_CHANGE_SUCCESSFUL { Ok(()) } else { Err("modo-recusado".into()) }
}

/// Volta ao modo salvo no registro (o de antes da troca provisória).
fn reverter_pendente(token: Option<u64>) {
    let Ok(mut pendente) = PENDENTE.lock() else { return };
    if pendente.as_ref().is_some_and(|p| token.is_none_or(|t| t == p.token)) {
        let p = pendente.take().unwrap();
        let _ = mudar(&p.monitor, None, CDS_TYPE(0));
    }
}

/// Aplica o modo só por enquanto e devolve o token para confirmar. Sem confirmação no prazo, volta.
#[tauri::command]
pub fn aplicar_modo(monitor: String, largura: u32, altura: u32, hz: u32) -> Result<u64, String> {
    let alvo = Modo { largura, altura, hz };
    let (_, mut d) = modos_de(&largo(&monitor)).into_iter().find(|(m, _)| *m == alvo).ok_or_else(|| "modo-recusado".to_string())?;
    d.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY | DM_BITSPERPEL;
    reverter_pendente(None);
    mudar(&monitor, Some(&d), CDS_TYPE(0))?;
    let token = PROXIMO.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut p) = PENDENTE.lock() {
        *p = Some(Pendente { token, monitor, modo: d });
    }
    std::thread::spawn(move || {
        std::thread::sleep(PRAZO_CONFIRMAR);
        reverter_pendente(Some(token));
    });
    Ok(token)
}

/// Mantém o modo provisório: grava no registro para valer depois de reiniciar.
#[tauri::command]
pub fn manter_modo(token: u64) -> Result<(), String> {
    let mut pendente = PENDENTE.lock().map_err(crate::biblioteca::erro)?;
    match pendente.take() {
        Some(p) if p.token == token => mudar(&p.monitor, Some(&p.modo), CDS_UPDATEREGISTRY),
        outro => {
            *pendente = outro;
            Err("prazo-esgotado".into())
        }
    }
}

#[tauri::command]
pub fn reverter_modo(token: u64) {
    reverter_pendente(Some(token));
}

#[tauri::command]
pub fn definir_hdr(monitor: String, ligado: bool) -> Result<(), String> {
    let c = caminhos().into_iter().find(|c| nome_gdi(c) == monitor).ok_or_else(|| "sem-monitor".to_string())?;
    let mut estado = DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE {
        header: cabecalho::<DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE>(DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE, c.targetInfo.adapterId, c.targetInfo.id),
        ..Default::default()
    };
    estado.Anonymous.value = ligado as u32;
    // SAFETY: pacote com cabeçalho e tamanho corretos.
    if unsafe { DisplayConfigSetDeviceInfo(&estado.header) } == 0 { Ok(()) } else { Err("hdr-recusado".into()) }
}
