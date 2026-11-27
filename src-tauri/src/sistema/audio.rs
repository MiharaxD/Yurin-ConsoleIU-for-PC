//! Áudio: volume e mudo da saída padrão (Core Audio) e troca da saída padrão (`IPolicyConfig`).

// Os métodos da interface COM seguem os nomes do Windows (a vtable é por posição).
#![allow(non_snake_case)]
use serde::Serialize;
use windows::core::{interface, IUnknown, IUnknown_Vtbl, GUID, HRESULT, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCommunications, eConsole, eMultimedia, eRender, ERole, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
    DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, STGM_READ};

use super::em_thread_com;
use crate::biblioteca::erro;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Saida {
    id: String,
    nome: String,
    padrao: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EstadoAudio {
    /// Volume de 0 a 100 da saída padrão (`None` sem saída).
    volume: Option<u32>,
    mudo: bool,
    saidas: Vec<Saida>,
}

fn enumerador() -> Result<IMMDeviceEnumerator, String> {
    // SAFETY: CLSID e interface do Core Audio; COM iniciado pela thread de `em_thread_com`.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(erro)
}

fn id_de(dispositivo: &IMMDevice) -> Result<String, String> {
    // SAFETY: GetId devolve uma string alocada pelo COM, liberada aqui depois de copiada.
    unsafe {
        let p = dispositivo.GetId().map_err(erro)?;
        let id = p.to_string().map_err(erro);
        CoTaskMemFree(Some(p.0 as *const _));
        id
    }
}

fn nome_de(dispositivo: &IMMDevice) -> String {
    // SAFETY: leitura de propriedade pelo IPropertyStore do dispositivo.
    unsafe {
        dispositivo
            .OpenPropertyStore(STGM_READ)
            .and_then(|p| p.GetValue(&PKEY_Device_FriendlyName))
            .map(|v| v.to_string())
            .unwrap_or_default()
    }
}

fn volume_padrao() -> Result<Option<IAudioEndpointVolume>, String> {
    // SAFETY: sem saída padrão, GetDefaultAudioEndpoint falha e devolvemos `None`.
    unsafe {
        let Ok(padrao) = enumerador()?.GetDefaultAudioEndpoint(eRender, eConsole) else { return Ok(None) };
        padrao.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).map(Some).map_err(erro)
    }
}

#[tauri::command]
pub async fn estado_audio() -> Result<EstadoAudio, String> {
    em_thread_com(|| unsafe {
        let en = enumerador()?;
        let padrao = en.GetDefaultAudioEndpoint(eRender, eConsole).ok().and_then(|d| id_de(&d).ok());
        let colecao = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).map_err(erro)?;
        let mut saidas = Vec::new();
        for i in 0..colecao.GetCount().map_err(erro)? {
            let d = colecao.Item(i).map_err(erro)?;
            let id = id_de(&d)?;
            saidas.push(Saida { padrao: padrao.as_deref() == Some(&id), nome: nome_de(&d), id });
        }
        let (volume, mudo) = match volume_padrao()? {
            Some(v) => (
                Some((v.GetMasterVolumeLevelScalar().map_err(erro)? * 100.0).round() as u32),
                v.GetMute().map_err(erro)?.as_bool(),
            ),
            None => (None, false),
        };
        Ok(EstadoAudio { volume, mudo, saidas })
    })
}

#[tauri::command]
pub async fn definir_volume(volume: u32) -> Result<(), String> {
    em_thread_com(move || unsafe {
        let v = volume_padrao()?.ok_or_else(|| "sem-saida".to_string())?;
        v.SetMasterVolumeLevelScalar(volume.min(100) as f32 / 100.0, std::ptr::null()).map_err(erro)
    })
}

#[tauri::command]
pub async fn definir_mudo(mudo: bool) -> Result<(), String> {
    em_thread_com(move || unsafe {
        let v = volume_padrao()?.ok_or_else(|| "sem-saida".to_string())?;
        v.SetMute(mudo, std::ptr::null()).map_err(erro)
    })
}

/// `IPolicyConfig` (não documentada, estável desde o Windows 7). Só `SetDefaultEndpoint` é usado; os
/// métodos anteriores existem para manter a ordem da vtable.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn GetMixFormat(&self, a: PCWSTR, b: *mut *mut core::ffi::c_void) -> HRESULT;
    fn GetDeviceFormat(&self, a: PCWSTR, b: i32, c: *mut *mut core::ffi::c_void) -> HRESULT;
    fn ResetDeviceFormat(&self, a: PCWSTR) -> HRESULT;
    fn SetDeviceFormat(&self, a: PCWSTR, b: *mut core::ffi::c_void, c: *mut core::ffi::c_void) -> HRESULT;
    fn GetProcessingPeriod(&self, a: PCWSTR, b: i32, c: *mut i64, d: *mut i64) -> HRESULT;
    fn SetProcessingPeriod(&self, a: PCWSTR, b: *mut i64) -> HRESULT;
    fn GetShareMode(&self, a: PCWSTR, b: *mut core::ffi::c_void) -> HRESULT;
    fn SetShareMode(&self, a: PCWSTR, b: *mut core::ffi::c_void) -> HRESULT;
    fn GetPropertyValue(&self, a: PCWSTR, b: *const core::ffi::c_void, c: *mut core::ffi::c_void) -> HRESULT;
    fn SetPropertyValue(&self, a: PCWSTR, b: *const core::ffi::c_void, c: *mut core::ffi::c_void) -> HRESULT;
    fn SetDefaultEndpoint(&self, id: PCWSTR, papel: ERole) -> HRESULT;
}

const CPOLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

/// Torna `id` a saída padrão para tudo (jogos, mídia e chamadas).
#[tauri::command]
pub async fn definir_saida(id: String) -> Result<(), String> {
    em_thread_com(move || unsafe {
        let politica: IPolicyConfig = CoCreateInstance(&CPOLICY_CONFIG_CLIENT, None, CLSCTX_ALL).map_err(erro)?;
        let largo: Vec<u16> = id.encode_utf16().chain(std::iter::once(0)).collect();
        for papel in [eConsole, eMultimedia, eCommunications] {
            politica.SetDefaultEndpoint(PCWSTR(largo.as_ptr()), papel).ok().map_err(erro)?;
        }
        Ok(())
    })
}
