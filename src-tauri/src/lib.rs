mod arquivos;
mod biblioteca;
mod controle;
mod entrada;
mod menu;
mod sistema;
mod teclado;
mod web;

use biblioteca::{arte, emuladores, screenscraper, steamgriddb};
use tauri::Manager;

/// Fecha o Yurin e devolve o usuário à área de trabalho do Windows.
#[tauri::command]
fn sair_para_windows(app: tauri::AppHandle) {
    app.exit(0);
}

/// Traz a janela do Yurin para a frente (fim de um jogo, "Abrir o Yurin" no menu rápido). O "sempre no topo" por um
/// instante contorna o bloqueio do Windows a programas em segundo plano que pedem o foco.
pub(crate) fn trazer_janela(app: &tauri::AppHandle) {
    menu::fechar(app, false);
    if let Some(janela) = app.get_webview_window("main") {
        let _ = janela.unminimize();
        let _ = janela.show();
        let _ = janela.set_always_on_top(true);
        let _ = janela.set_focus();
        let _ = janela.set_always_on_top(false);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let banco = biblioteca::abrir(app.handle())?;
            app.manage(banco);
            menu::criar(app.handle())?;
            teclado::criar(app.handle())?;
            controle::iniciar(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            sair_para_windows,
            controle::vibrar_controle,
            menu::abrir_menu_rapido,
            menu::fechar_menu_rapido,
            menu::ir_para_yurin,
            menu::alternar_para_janela,
            teclado::abrir_teclado,
            teclado::fechar_teclado,
            teclado::digitar,
            teclado::tecla_especial,
            web::caminho_brave,
            web::definir_brave,
            web::normalizar_endereco,
            web::abrir_brave,
            arquivos::listar_pasta,
            arquivos::locais_arquivos,
            arquivos::abrir_arquivo,
            arquivos::criar_pasta,
            arquivos::renomear,
            arquivos::colar,
            arquivos::para_lixeira,
            arquivos::extrair,
            sistema::abrir_configuracao_windows,
            #[cfg(windows)]
            sistema::audio::estado_audio,
            #[cfg(windows)]
            sistema::audio::definir_volume,
            #[cfg(windows)]
            sistema::audio::definir_mudo,
            #[cfg(windows)]
            sistema::audio::definir_saida,
            #[cfg(windows)]
            sistema::wifi::estado_wifi,
            #[cfg(windows)]
            sistema::wifi::buscar_redes,
            #[cfg(windows)]
            sistema::wifi::conectar_wifi,
            #[cfg(windows)]
            sistema::wifi::desconectar_wifi,
            #[cfg(windows)]
            sistema::tela::monitores,
            #[cfg(windows)]
            sistema::tela::aplicar_modo,
            #[cfg(windows)]
            sistema::tela::manter_modo,
            #[cfg(windows)]
            sistema::tela::reverter_modo,
            #[cfg(windows)]
            sistema::tela::definir_hdr,
            #[cfg(windows)]
            sistema::energia::planos_de_energia,
            #[cfg(windows)]
            sistema::energia::definir_plano_de_energia,
            #[cfg(windows)]
            sistema::energia::energia,
            #[cfg(windows)]
            sistema::midia::midia_atual,
            #[cfg(windows)]
            sistema::midia::controlar_midia,
            entrada::perfil_da_janela,
            entrada::definir_mouse_virtual,
            entrada::mouse_virtual_do_exe,
            entrada::definir_mouse_virtual_do_exe,
            entrada::fechar_janela_anterior,
            entrada::listar_janelas,
            biblioteca::sessao::sessao_atual,
            biblioteca::sessao::fechar_jogo,
            biblioteca::listar_jogos,
            biblioteca::importar_lojas,
            biblioteca::iniciar_jogo,
            biblioteca::instalar_jogo,
            biblioteca::definir_favorito,
            biblioteca::adicionar_jogo_manual,
            biblioteca::editar_jogo_manual,
            biblioteca::remover_jogo,
            biblioteca::ler_config,
            biblioteca::gravar_config,
            arte::definir_arte_arquivo,
            arte::remover_arte,
            steamgriddb::steamgriddb_configurado,
            steamgriddb::definir_chave_steamgriddb,
            steamgriddb::buscar_artes,
            steamgriddb::definir_arte_url,
            steamgriddb::completar_artes,
            screenscraper::screenscraper_configurado,
            screenscraper::definir_credenciais_screenscraper,
            biblioteca::igdb::igdb_configurado,
            biblioteca::igdb::definir_credenciais_igdb,
            biblioteca::igdb::buscar_metadados,
            biblioteca::igdb::completar_metadados,
            biblioteca::contas::importar_contas,
            biblioteca::contas::steam_configurado,
            biblioteca::contas::definir_chave_steam,
            emuladores::perfis_emulador,
            emuladores::listar_emuladores,
            emuladores::adicionar_emulador,
            emuladores::editar_emulador,
            emuladores::remover_emulador,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Yurin");
}
