//! Mídia em reprodução no Windows (Controles de Transporte de Mídia do sistema, os mesmos do painel de volume):
//! título, artista e estado da sessão atual; tocar/pausar e trocar de faixa. Só lê e pede ao app que toca.

use serde::Serialize;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Sessao,
    GlobalSystemMediaTransportControlsSessionManager as Gerenciador,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Estado,
};

use super::em_thread_com;
use crate::biblioteca::erro;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Midia {
    titulo: String,
    artista: String,
    tocando: bool,
}

/// Sessão de mídia atual (`None` quando nada toca nem está pausado).
fn sessao() -> Result<Option<Sessao>, String> {
    let gerenciador = Gerenciador::RequestAsync().and_then(|op| op.join()).map_err(erro)?;
    Ok(gerenciador.GetCurrentSession().ok())
}

#[tauri::command]
pub async fn midia_atual() -> Result<Option<Midia>, String> {
    em_thread_com(|| {
        let Some(sessao) = sessao()? else { return Ok(None) };
        let propriedades = sessao.TryGetMediaPropertiesAsync().and_then(|op| op.join()).map_err(erro)?;
        let titulo = propriedades.Title().map(|t| t.to_string()).unwrap_or_default();
        if titulo.is_empty() {
            return Ok(None);
        }
        let artista = propriedades.Artist().map(|t| t.to_string()).unwrap_or_default();
        let tocando = sessao
            .GetPlaybackInfo()
            .and_then(|info| info.PlaybackStatus())
            .map(|estado| estado == Estado::Playing)
            .unwrap_or(false);
        Ok(Some(Midia { titulo, artista, tocando }))
    })
}

/// `acao`: "alternar" (tocar/pausar), "proxima" ou "anterior" (lista fechada).
#[tauri::command]
pub async fn controlar_midia(acao: String) -> Result<(), String> {
    em_thread_com(move || {
        let sessao = sessao()?.ok_or_else(|| "sem-midia".to_string())?;
        let pedido = match acao.as_str() {
            "alternar" => sessao.TryTogglePlayPauseAsync(),
            "proxima" => sessao.TrySkipNextAsync(),
            "anterior" => sessao.TrySkipPreviousAsync(),
            _ => return Err("acao-invalida".to_string()),
        };
        pedido.and_then(|op| op.join()).map_err(erro)?;
        Ok(())
    })
}
