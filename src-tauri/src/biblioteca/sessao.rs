//! Tempo de jogo: depois de iniciar, procura processos cujo executável está dentro da pasta do jogo,
//! mede enquanto houver algum e, ao fechar, soma o tempo, avisa a UI e traz a janela do Yurin de volta.
//! A partida em andamento fica em `ATUAL`, para o menu rápido mostrar e fechar o jogo.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::{AppHandle, Emitter, Manager};

use super::{agora, erro, Banco};

/// Quanto esperar o jogo aparecer (a loja pode atualizar ou abrir um launcher antes).
const ESPERA_MAXIMA: Duration = Duration::from_secs(5 * 60);
const INTERVALO: Duration = Duration::from_secs(5);
/// Verificações seguidas sem processo para considerar o jogo fechado (cobre trocas de executável).
const AUSENCIAS_PARA_FECHAR: u32 = 3;

pub const EVENTO_BIBLIOTECA: &str = "biblioteca-mudou";

#[derive(Serialize, Clone)]
pub struct SessaoAtual {
    id: String,
    titulo: String,
    /// Início da partida (segundos desde 1970), contado de quando o processo apareceu.
    desde: i64,
    #[serde(skip)]
    pasta: String,
    /// App (loja "app"): mede o tempo e pode ser fechado, mas o controle segue o perfil dele (mouse virtual).
    #[serde(skip)]
    app: bool,
}

static ATUAL: Mutex<Option<SessaoAtual>> = Mutex::new(None);

fn atual() -> Option<SessaoAtual> {
    ATUAL.lock().ok().and_then(|a| a.clone())
}

/// Se o executável pertence ao jogo em andamento (o controle não age sobre o jogo). Apps abertos pelo
/// Yurin não contam: neles vale o perfil de controle.
pub fn em_jogo(exe: &Path) -> bool {
    atual().is_some_and(|s| !s.app && dentro(exe, &s.pasta))
}

/// Jogo em andamento (o último aberto pelo Yurin que ainda roda), se houver.
#[tauri::command]
pub fn sessao_atual() -> Option<SessaoAtual> {
    atual()
}

/// Encerra os processos do jogo em andamento (os de dentro da pasta dele). O vigia percebe o fechamento
/// e soma o tempo como de costume.
#[tauri::command]
pub fn fechar_jogo() -> Result<(), String> {
    let sessao = atual().ok_or_else(|| "sem-jogo".to_string())?;
    let mut sistema = System::new().map_err(erro)?;
    sistema.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet),
    );
    let mut algum = false;
    for processo in sistema.processes().values() {
        if processo.exe().is_some_and(|exe| dentro(exe, &sessao.pasta)) {
            algum |= processo.kill();
        }
    }
    if algum { Ok(()) } else { Err("jogo-nao-fechou".into()) }
}

fn em_execucao(sistema: &mut System, pasta: &str) -> bool {
    sistema.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet),
    );
    sistema
        .processes()
        .values()
        .any(|p| p.exe().is_some_and(|exe| dentro(exe, pasta)))
}

fn dentro(exe: &Path, pasta: &str) -> bool {
    exe.to_string_lossy().to_lowercase().starts_with(pasta)
}

pub fn vigiar(app: AppHandle, id: String, pasta: PathBuf, eh_app: bool) {
    // Pasta normalizada em minúsculas e com separador no fim, para não casar "Jogo" com "Jogo 2".
    let mut pasta = pasta.to_string_lossy().to_lowercase();
    if !pasta.ends_with('\\') {
        pasta.push('\\');
    }
    thread::spawn(move || {
        let Ok(mut sistema) = System::new() else { return };
        let espera = Instant::now();
        while !em_execucao(&mut sistema, &pasta) {
            if espera.elapsed() > ESPERA_MAXIMA {
                return;
            }
            thread::sleep(INTERVALO);
        }

        let titulo = app
            .state::<Banco>()
            .conn()
            .ok()
            .and_then(|c| c.query_row("SELECT titulo FROM jogos WHERE id = ?1", params![id], |r| r.get(0)).optional().ok().flatten())
            .unwrap_or_default();
        if let Ok(mut a) = ATUAL.lock() {
            *a = Some(SessaoAtual { id: id.clone(), titulo, desde: agora(), pasta: pasta.clone(), app: eh_app });
        }

        let inicio = Instant::now();
        let mut ausencias = 0;
        while ausencias < AUSENCIAS_PARA_FECHAR {
            thread::sleep(INTERVALO);
            ausencias = if em_execucao(&mut sistema, &pasta) { 0 } else { ausencias + 1 };
        }
        if let Ok(mut a) = ATUAL.lock() {
            if a.as_ref().is_some_and(|s| s.id == id) {
                *a = None;
            }
        }
        let segundos = inicio.elapsed().saturating_sub(INTERVALO * AUSENCIAS_PARA_FECHAR).as_secs() as i64;

        if let Ok(conn) = app.state::<Banco>().conn() {
            let _ = conn.execute(
                "UPDATE jogos SET tempo_jogado = tempo_jogado + ?1, ultima_partida = ?2 WHERE id = ?3",
                params![segundos, agora(), id],
            );
        }
        let _ = app.emit(EVENTO_BIBLIOTECA, ());
        crate::trazer_janela(&app);
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_casa_a_pasta_exata() {
        assert!(dentro(Path::new(r"C:\Jogos\Jogo\bin\jogo.exe"), r"c:\jogos\jogo\"));
        assert!(!dentro(Path::new(r"C:\Jogos\Jogo 2\jogo.exe"), r"c:\jogos\jogo\"));
    }
}
