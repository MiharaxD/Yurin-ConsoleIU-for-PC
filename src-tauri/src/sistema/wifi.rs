//! Wi-Fi pela WLAN API: lista redes, conecta (perfil salvo ou senha nova) e desconecta. Redes
//! corporativas (802.1X) e WEP ficam para o Configurações do Windows.

use serde::Serialize;
use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::WiFi::*;

use crate::biblioteca::erro;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Rede {
    ssid: String,
    /// Qualidade do sinal, de 0 a 100.
    sinal: u32,
    protegida: bool,
    conectada: bool,
    /// Já tem perfil salvo no Windows (conecta sem pedir senha).
    salva: bool,
    /// Dá para conectar daqui (aberta, WPA/WPA2/WPA3 pessoal).
    suportada: bool,
    #[serde(skip)]
    perfil: String,
    #[serde(skip)]
    seguranca: Option<(&'static str, &'static str)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EstadoWifi {
    /// Há adaptador Wi-Fi.
    disponivel: bool,
    redes: Vec<Rede>,
}

/// Sessão da WLAN API com a primeira interface Wi-Fi; fecha ao sair de escopo.
struct Sessao {
    handle: HANDLE,
    interface: Option<GUID>,
}

impl Sessao {
    fn abrir() -> Result<Self, String> {
        let mut versao = 0u32;
        let mut handle = HANDLE::default();
        // SAFETY: saídas válidas; a lista é liberada com WlanFreeMemory.
        unsafe {
            // Sem adaptador Wi-Fi o serviço WLAN costuma nem estar rodando: é o mesmo que "sem Wi-Fi".
            const SERVICO_PARADO: u32 = 1062;
            match WlanOpenHandle(2, None, &mut versao, &mut handle) {
                0 => {}
                SERVICO_PARADO => return Ok(Sessao { handle: HANDLE::default(), interface: None }),
                r => codigo(r)?,
            }
            let mut lista: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
            let mut interface = None;
            if WlanEnumInterfaces(handle, None, &mut lista) == 0 && !lista.is_null() {
                if (*lista).dwNumberOfItems > 0 {
                    interface = Some((*lista).InterfaceInfo[0].InterfaceGuid);
                }
                WlanFreeMemory(lista.cast());
            }
            Ok(Sessao { handle, interface })
        }
    }

    fn interface(&self) -> Result<GUID, String> {
        self.interface.ok_or_else(|| "sem-wifi".to_string())
    }
}

impl Drop for Sessao {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // SAFETY: handle aberto em `abrir`.
            unsafe { WlanCloseHandle(self.handle, None) };
        }
    }
}

fn codigo(r: u32) -> Result<(), String> {
    if r == 0 { Ok(()) } else { Err(erro(windows::core::Error::from(windows::Win32::Foundation::WIN32_ERROR(r).to_hresult()))) }
}

/// Autenticação e cifra do perfil XML, ou `None` se o Yurin não conecta essa rede.
fn seguranca(auth: DOT11_AUTH_ALGORITHM, cifra: DOT11_CIPHER_ALGORITHM) -> Option<(&'static str, &'static str)> {
    let autenticacao = match auth {
        DOT11_AUTH_ALGO_80211_OPEN if cifra == DOT11_CIPHER_ALGO_NONE => return Some(("open", "none")),
        DOT11_AUTH_ALGO_RSNA_PSK => "WPA2PSK",
        DOT11_AUTH_ALGO_WPA3_SAE => "WPA3SAE",
        DOT11_AUTH_ALGO_WPA_PSK => "WPAPSK",
        _ => return None,
    };
    let criptografia = match cifra {
        DOT11_CIPHER_ALGO_CCMP | DOT11_CIPHER_ALGO_CCMP_256 => "AES",
        DOT11_CIPHER_ALGO_TKIP => "TKIP",
        _ => return None,
    };
    Some((autenticacao, criptografia))
}

fn escapar_xml(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Perfil WLAN (formato do Windows) para uma rede pessoal; a senha fica guardada pelo Windows.
fn perfil_xml(ssid: &str, (autenticacao, criptografia): (&str, &str), senha: Option<&str>) -> String {
    let hex: String = ssid.bytes().map(|b| format!("{b:02X}")).collect();
    let ssid = escapar_xml(ssid);
    let chave = senha
        .filter(|_| autenticacao != "open")
        .map(|s| {
            format!(
                "<sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>{}</keyMaterial></sharedKey>",
                escapar_xml(s)
            )
        })
        .unwrap_or_default();
    format!(
        r#"<?xml version="1.0"?><WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1"><name>{ssid}</name><SSIDConfig><SSID><hex>{hex}</hex><name>{ssid}</name></SSID></SSIDConfig><connectionType>ESS</connectionType><connectionMode>auto</connectionMode><MSM><security><authEncryption><authentication>{autenticacao}</authentication><encryption>{criptografia}</encryption><useOneX>false</useOneX></authEncryption>{chave}</security></MSM></WLANProfile>"#
    )
}

fn listar(sessao: &Sessao) -> Result<Vec<Rede>, String> {
    let interface = sessao.interface()?;
    let mut lista: *mut WLAN_AVAILABLE_NETWORK_LIST = std::ptr::null_mut();
    let mut redes: Vec<Rede> = Vec::new();
    // SAFETY: a lista tem `dwNumberOfItems` entradas a partir de `Network`; liberada no fim.
    unsafe {
        codigo(WlanGetAvailableNetworkList(sessao.handle, &interface, 0, None, &mut lista))?;
        let itens = std::slice::from_raw_parts((*lista).Network.as_ptr(), (*lista).dwNumberOfItems as usize);
        for n in itens {
            let tamanho = (n.dot11Ssid.uSSIDLength as usize).min(32);
            let ssid = String::from_utf8_lossy(&n.dot11Ssid.ucSSID[..tamanho]).into_owned();
            if ssid.is_empty() {
                continue;
            }
            let conectada = n.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED != 0;
            let salva = n.dwFlags & WLAN_AVAILABLE_NETWORK_HAS_PROFILE != 0;
            let seg = seguranca(n.dot11DefaultAuthAlgorithm, n.dot11DefaultCipherAlgorithm);
            let perfil = super::de_utf16(&n.strProfileName);
            // A mesma rede aparece uma vez por perfil e outra sem perfil: junta as duas.
            if let Some(r) = redes.iter_mut().find(|r| r.ssid == ssid) {
                r.sinal = r.sinal.max(n.wlanSignalQuality);
                r.conectada |= conectada;
                if salva && !r.salva {
                    r.salva = true;
                    r.perfil = perfil;
                }
                r.suportada = r.salva || r.seguranca.is_some();
                continue;
            }
            redes.push(Rede {
                sinal: n.wlanSignalQuality,
                protegida: n.bSecurityEnabled.as_bool(),
                conectada,
                salva,
                suportada: salva || seg.is_some(),
                perfil: if salva { perfil } else { ssid.clone() },
                seguranca: seg,
                ssid,
            });
        }
        WlanFreeMemory(lista.cast());
    }
    redes.sort_by(|a, b| b.conectada.cmp(&a.conectada).then(b.sinal.cmp(&a.sinal)));
    Ok(redes)
}

#[tauri::command]
pub async fn estado_wifi() -> Result<EstadoWifi, String> {
    let sessao = Sessao::abrir()?;
    if sessao.interface.is_none() {
        return Ok(EstadoWifi { disponivel: false, redes: Vec::new() });
    }
    Ok(EstadoWifi { disponivel: true, redes: listar(&sessao)? })
}

/// Pede uma busca nova de redes (o resultado aparece alguns segundos depois).
#[tauri::command]
pub async fn buscar_redes() -> Result<(), String> {
    let sessao = Sessao::abrir()?;
    let interface = sessao.interface()?;
    // SAFETY: interface válida da sessão.
    codigo(unsafe { WlanScan(sessao.handle, &interface, None, None, None) })
}

/// Conecta à rede: com perfil salvo, sem senha; senão cria o perfil com a senha informada.
#[tauri::command]
pub async fn conectar_wifi(ssid: String, senha: Option<String>) -> Result<(), String> {
    let sessao = Sessao::abrir()?;
    let interface = sessao.interface()?;
    let rede = listar(&sessao)?.into_iter().find(|r| r.ssid == ssid).ok_or_else(|| "rede-sumiu".to_string())?;
    if !rede.salva {
        let seg = rede.seguranca.ok_or_else(|| "rede-nao-suportada".to_string())?;
        let senha = senha.as_deref().map(str::trim_end).filter(|s| !s.is_empty());
        if seg.0 != "open" && senha.is_none() {
            return Err("senha-necessaria".into());
        }
        let xml: Vec<u16> = perfil_xml(&ssid, seg, senha).encode_utf16().chain(std::iter::once(0)).collect();
        let mut motivo = 0u32;
        // SAFETY: XML terminado em zero; o Windows valida e guarda o perfil.
        codigo(unsafe {
            WlanSetProfile(sessao.handle, &interface, 0, PCWSTR(xml.as_ptr()), PCWSTR::null(), true, None, &mut motivo)
        })
        .map_err(|_| "senha-invalida".to_string())?;
    }
    let perfil: Vec<u16> = rede.perfil.encode_utf16().chain(std::iter::once(0)).collect();
    let parametros = WLAN_CONNECTION_PARAMETERS {
        wlanConnectionMode: wlan_connection_mode_profile,
        strProfile: PCWSTR(perfil.as_ptr()),
        pDot11Ssid: std::ptr::null_mut(),
        pDesiredBssidList: std::ptr::null_mut(),
        dot11BssType: dot11_BSS_type_infrastructure,
        dwFlags: 0,
    };
    // SAFETY: parâmetros apontam para `perfil`, vivo até o fim da chamada.
    codigo(unsafe { WlanConnect(sessao.handle, &interface, &parametros, None) })
}

#[tauri::command]
pub async fn desconectar_wifi() -> Result<(), String> {
    let sessao = Sessao::abrir()?;
    let interface = sessao.interface()?;
    // SAFETY: interface válida da sessão.
    codigo(unsafe { WlanDisconnect(sessao.handle, &interface, None) })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn perfil_com_senha_escapada() {
        let xml = perfil_xml("Casa & Cia", ("WPA2PSK", "AES"), Some("a<b"));
        assert!(xml.contains("<name>Casa &amp; Cia</name>"));
        assert!(xml.contains("<hex>436173612026204369 61</hex>".replace(' ', "").as_str()));
        assert!(xml.contains("<keyMaterial>a&lt;b</keyMaterial>"));
        let aberta = perfil_xml("Livre", ("open", "none"), Some("ignorada"));
        assert!(!aberta.contains("sharedKey"));
    }

    #[test]
    fn redes_suportadas() {
        assert_eq!(seguranca(DOT11_AUTH_ALGO_RSNA_PSK, DOT11_CIPHER_ALGO_CCMP), Some(("WPA2PSK", "AES")));
        assert_eq!(seguranca(DOT11_AUTH_ALGO_80211_OPEN, DOT11_CIPHER_ALGO_NONE), Some(("open", "none")));
        assert_eq!(seguranca(DOT11_AUTH_ALGORITHM(8), DOT11_CIPHER_ALGO_CCMP), None);
    }
}
