//! Energia: planos de energia (Power API) e suspender, reiniciar ou desligar o PC.

use serde::Serialize;
use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, LocalFree, ERROR_SUCCESS, HANDLE, HLOCAL, LUID};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Power::{
    PowerEnumerate, PowerGetActiveScheme, PowerReadFriendlyName, PowerSetActiveScheme, SetSuspendState, ACCESS_SCHEME,
};
use windows::Win32::System::Shutdown::{
    ExitWindowsEx, EWX_POWEROFF, EWX_REBOOT, SHTDN_REASON_FLAG_PLANNED, SHTDN_REASON_MAJOR_OTHER,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use crate::biblioteca::erro;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plano {
    id: String,
    nome: String,
    ativo: bool,
}

fn guid_texto(g: &GUID) -> String {
    format!("{g:?}").to_lowercase()
}

fn plano_ativo() -> Option<GUID> {
    let mut p: *mut GUID = std::ptr::null_mut();
    // SAFETY: a API aloca o GUID com LocalAlloc; copiamos e liberamos.
    unsafe {
        if PowerGetActiveScheme(None, &mut p) != ERROR_SUCCESS || p.is_null() {
            return None;
        }
        let g = *p;
        let _ = LocalFree(Some(HLOCAL(p.cast())));
        Some(g)
    }
}

fn nome_do_plano(g: &GUID) -> String {
    let mut tamanho = 0u32;
    // SAFETY: primeira chamada mede; a segunda preenche o buffer com o tamanho informado.
    unsafe {
        let _ = PowerReadFriendlyName(None, Some(g), None, None, None, &mut tamanho);
        let mut buffer = vec![0u16; (tamanho as usize).div_ceil(2).max(1)];
        if PowerReadFriendlyName(None, Some(g), None, None, Some(buffer.as_mut_ptr().cast()), &mut tamanho) != ERROR_SUCCESS {
            return String::new();
        }
        super::de_utf16(&buffer)
    }
}

fn planos() -> Vec<GUID> {
    let mut lista = Vec::new();
    for indice in 0.. {
        let mut g = GUID::zeroed();
        let mut tamanho = size_of::<GUID>() as u32;
        // SAFETY: buffer do tamanho de um GUID; a enumeração termina com erro (ERROR_NO_MORE_ITEMS).
        let r = unsafe {
            PowerEnumerate(None, None, None, ACCESS_SCHEME, indice, Some((&mut g as *mut GUID).cast()), &mut tamanho)
        };
        if r != ERROR_SUCCESS {
            break;
        }
        lista.push(g);
    }
    lista
}

#[tauri::command]
pub fn planos_de_energia() -> Vec<Plano> {
    let ativo = plano_ativo();
    planos()
        .into_iter()
        .map(|g| Plano { id: guid_texto(&g), nome: nome_do_plano(&g), ativo: Some(g) == ativo })
        .collect()
}

#[tauri::command]
pub fn definir_plano_de_energia(id: String) -> Result<(), String> {
    let g = planos().into_iter().find(|g| guid_texto(g) == id).ok_or_else(|| "plano-desconhecido".to_string())?;
    // SAFETY: GUID de um plano existente.
    let r = unsafe { PowerSetActiveScheme(None, Some(&g)) };
    if r == ERROR_SUCCESS { Ok(()) } else { Err(erro(windows::core::Error::from(r.to_hresult()))) }
}

/// Suspender, reiniciar e desligar pedem o privilégio de desligamento ligado no processo.
fn habilitar_desligamento() -> Result<(), String> {
    // SAFETY: token do próprio processo, fechado no fim; estruturas preenchidas aqui.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token).map_err(erro)?;
        let mut luid = LUID::default();
        let r = LookupPrivilegeValueW(PCWSTR::null(), SE_SHUTDOWN_NAME, &mut luid).and_then(|_| {
            let privilegios = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }],
            };
            AdjustTokenPrivileges(token, false, Some(&privilegios), 0, None, None)
        });
        let _ = CloseHandle(token);
        r.map_err(erro)
    }
}

/// `acao`: "suspender", "reiniciar" ou "desligar".
#[tauri::command]
pub fn energia(acao: String) -> Result<(), String> {
    habilitar_desligamento()?;
    let motivo = SHTDN_REASON_MAJOR_OTHER | SHTDN_REASON_FLAG_PLANNED;
    // SAFETY: chamadas do sistema com o privilégio de desligamento já habilitado.
    unsafe {
        match acao.as_str() {
            "suspender" => {
                if !SetSuspendState(false, false, false) {
                    return Err(erro(windows::core::Error::from_thread()));
                }
                Ok(())
            }
            "reiniciar" => ExitWindowsEx(EWX_REBOOT, motivo).map_err(erro),
            "desligar" => ExitWindowsEx(EWX_POWEROFF, motivo).map_err(erro),
            _ => Err("acao-desconhecida".into()),
        }
    }
}
