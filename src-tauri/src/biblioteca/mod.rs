//! Biblioteca local: banco SQLite em `%APPDATA%\<identificador>\biblioteca.db`, pasta `midia\` ao lado
//! e importadores das lojas. Os comandos Tauri daqui são a única porta da UI para os jogos.

pub mod arte;
mod battlenet;
pub mod contas;
mod ea;
pub mod emuladores;
mod epic;
mod gog;
pub mod igdb;
mod registro;
pub mod screenscraper;
pub mod sessao;
pub mod steamgriddb;
mod steam;
mod ubisoft;
mod vdf;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

/// Lojas de itens adicionados à mão, com executável próprio: jogos manuais e apps.
const LOJAS_LOCAIS: [&str; 2] = ["manual", "app"];
const SQL_LOCAL: &str = "loja IN ('manual', 'app')";

/// Jogo achado por um importador, antes de ir para o banco.
pub struct Encontrado {
    pub loja: &'static str,
    pub externo: String,
    pub titulo: String,
    pub pasta: Option<String>,
    /// URL da loja (aberta pelo sistema) ou executável, que roda com `argumentos`.
    pub iniciar: String,
    pub argumentos: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Jogo {
    id: String,
    /// `steam`, `epic`, `gog`, `ea`, `ubisoft`, `battlenet`, `manual`, `app` ou `rom`.
    loja: String,
    titulo: String,
    instalado: bool,
    favorito: bool,
    /// Segundos desde 1970 (UTC).
    ultima_partida: Option<i64>,
    adicionado_em: i64,
    /// Segundos jogados, medidos pela vigilância de processos.
    tempo_jogado: i64,
    /// Caminhos absolutos das artes (servidos à UI pelo protocolo `asset`).
    capa: Option<String>,
    banner: Option<String>,
    logo: Option<String>,
    icone: Option<String>,
    /// Cor de destaque tirada da capa (`#rrggbb`).
    cor: Option<String>,
    /// Só jogos manuais: executável e argumentos, para o formulário de edição.
    executavel: Option<String>,
    argumentos: Option<String>,
    /// Só ROMs: o emulador que as abre e o nome da plataforma dele.
    emulador: Option<i64>,
    plataforma: Option<String>,
    /// Metadados do IGDB (vazios até a busca).
    descricao: Option<String>,
    generos: Vec<String>,
    lancamento: Option<i64>,
    nota: Option<i64>,
    desenvolvedora: Option<String>,
    publicadora: Option<String>,
}

#[derive(Serialize)]
pub struct ResumoImportacao {
    /// Jogos instalados por loja; `None` quando a loja não está instalada no PC.
    lojas: BTreeMap<&'static str, Option<usize>>,
    /// ROMs achadas nas pastas dos emuladores.
    roms: usize,
}

pub struct Banco {
    conn: Mutex<Connection>,
    /// Pasta das artes; o banco guarda caminhos relativos a ela.
    pub midia: PathBuf,
}

impl Banco {
    pub fn conn(&self) -> Result<MutexGuard<'_, Connection>, String> {
        self.conn.lock().map_err(erro)
    }
}

const VERSAO_ESQUEMA: i32 = 6;

/// Chaves aceitas na tabela `config` (preferências da interface).
/// Chaves que a interface grava direto (`brave_caminho` só pelo comando `definir_brave`).
const CHAVES_CONFIG: &[&str] = &[
    "sons",
    "vibracao",
    "web_tela_cheia",
    "web_sites",
    // Barra do menu rápido (ordem e ocultos, JSON) e acessibilidade.
    "menu_barra",
    "texto_tamanho",
    "texto_negrito",
    "reduzir_movimento",
    "alto_contraste",
];

pub fn agora() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

pub fn erro(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn migrar(conn: &Connection) -> rusqlite::Result<()> {
    let versao: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if versao < 1 {
        conn.execute_batch(
            "CREATE TABLE jogos (
                id            TEXT PRIMARY KEY,   -- '<loja>:<id na loja>'
                loja          TEXT NOT NULL,
                externo       TEXT NOT NULL,
                titulo        TEXT NOT NULL,
                pasta         TEXT,
                iniciar       TEXT NOT NULL,      -- URL da loja ou caminho do executável
                instalado     INTEGER NOT NULL DEFAULT 1,
                favorito      INTEGER NOT NULL DEFAULT 0,
                ultima_partida INTEGER,
                adicionado_em INTEGER NOT NULL
            );
            CREATE INDEX jogos_loja ON jogos(loja);",
        )?;
    }
    if versao < 2 {
        conn.execute_batch(
            "ALTER TABLE jogos ADD COLUMN tempo_jogado INTEGER NOT NULL DEFAULT 0;
            ALTER TABLE jogos ADD COLUMN argumentos TEXT;
            ALTER TABLE jogos ADD COLUMN capa TEXT;     -- caminhos relativos à pasta de mídia
            ALTER TABLE jogos ADD COLUMN banner TEXT;
            ALTER TABLE jogos ADD COLUMN logo TEXT;
            ALTER TABLE jogos ADD COLUMN icone TEXT;
            ALTER TABLE jogos ADD COLUMN cor TEXT;
            ALTER TABLE jogos ADD COLUMN sgdb_id INTEGER; -- id do jogo no SteamGridDB, em cache
            CREATE TABLE config (chave TEXT PRIMARY KEY, valor TEXT NOT NULL);",
        )?;
    }
    if versao < 3 {
        conn.execute_batch(
            "CREATE TABLE emuladores (
                id          INTEGER PRIMARY KEY,
                perfil      TEXT NOT NULL,      -- id do perfil pronto ou 'personalizado'
                plataforma  TEXT NOT NULL,      -- nome exibido
                executavel  TEXT NOT NULL,
                argumentos  TEXT NOT NULL,      -- modelo com {rom}
                pasta_roms  TEXT NOT NULL,
                extensoes   TEXT NOT NULL       -- separadas por vírgula
            );
            ALTER TABLE jogos ADD COLUMN emulador INTEGER; -- só ROMs
            CREATE INDEX jogos_emulador ON jogos(emulador);",
        )?;
    }
    if versao < 4 {
        // Id do jogo no ScreenScraper, em cache; -1 quando ele não conhece a ROM.
        conn.execute_batch("ALTER TABLE jogos ADD COLUMN ss_id INTEGER;")?;
    }
    if versao < 5 {
        // Metadados do IGDB; `igdb_id` = -1 quando ele não conhece o jogo (não busca de novo sozinho).
        conn.execute_batch(
            "ALTER TABLE jogos ADD COLUMN igdb_id INTEGER;
            ALTER TABLE jogos ADD COLUMN descricao TEXT;
            ALTER TABLE jogos ADD COLUMN generos TEXT;        -- separados por '|'
            ALTER TABLE jogos ADD COLUMN lancamento INTEGER;  -- segundos desde 1970 (UTC)
            ALTER TABLE jogos ADD COLUMN nota INTEGER;        -- 0 a 100
            ALTER TABLE jogos ADD COLUMN desenvolvedora TEXT;
            ALTER TABLE jogos ADD COLUMN publicadora TEXT;",
        )?;
    }
    if versao < 6 {
        // Perfil de controle por executável (caminho em minúsculas): `mouse` ou `nenhum` (`entrada.rs`).
        conn.execute_batch("CREATE TABLE perfis_controle (exe TEXT PRIMARY KEY, perfil TEXT NOT NULL);")?;
    }
    conn.pragma_update(None, "user_version", VERSAO_ESQUEMA)
}

/// Abre (ou cria) o banco e a pasta de mídia na pasta de dados do app.
pub fn abrir(app: &AppHandle) -> Result<Banco, String> {
    let dados = app.path().app_data_dir().map_err(erro)?;
    abrir_em(&dados.join("biblioteca.db"), dados.join("midia"))
}

fn abrir_em(caminho: &Path, midia: PathBuf) -> Result<Banco, String> {
    std::fs::create_dir_all(&midia).map_err(erro)?;
    let conn = Connection::open(caminho).map_err(erro)?;
    conn.pragma_update(None, "journal_mode", "WAL").map_err(erro)?;
    migrar(&conn).map_err(erro)?;
    Ok(Banco { conn: Mutex::new(conn), midia })
}

/// Grava os jogos de uma loja (ou, nas ROMs, de um emulador): atualiza os achados e marca como não
/// instalados os que sumiram.
pub(crate) fn gravar(
    conn: &mut Connection,
    loja: &str,
    emulador: Option<i64>,
    achados: &[Encontrado],
) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    tx.execute("UPDATE jogos SET instalado = 0 WHERE loja = ?1 AND emulador IS ?2", params![loja, emulador])?;
    {
        let mut upsert = tx.prepare(
            "INSERT INTO jogos (id, loja, externo, titulo, pasta, iniciar, argumentos, instalado, adicionado_em, emulador)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET
                titulo = excluded.titulo, pasta = excluded.pasta,
                iniciar = excluded.iniciar, argumentos = excluded.argumentos, instalado = 1",
        )?;
        let quando = agora();
        for j in achados {
            let id = format!("{}:{}", j.loja, j.externo);
            upsert.execute(params![id, j.loja, j.externo, j.titulo, j.pasta, j.iniciar, j.argumentos, quando, emulador])?;
        }
    }
    tx.commit()
}

/// Traz o tempo e a última partida da Steam sem nunca diminuir o que o Yurin já mediu: a Steam
/// também conta as partidas abertas pelo Yurin, então vale o maior dos dois.
fn aplicar_tempos_steam(conn: &mut Connection, tempos: &[steam::Tempo]) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    {
        let mut atualizar = tx.prepare(
            "UPDATE jogos SET
                tempo_jogado = MAX(tempo_jogado, ?1),
                ultima_partida = CASE WHEN ?2 IS NULL THEN ultima_partida ELSE MAX(COALESCE(ultima_partida, 0), ?2) END
             WHERE id = ?3",
        )?;
        for t in tempos {
            atualizar.execute(params![t.segundos, t.ultima, format!("steam:{}", t.appid)])?;
        }
    }
    tx.commit()
}

fn listar(conn: &Connection, midia: &Path) -> rusqlite::Result<Vec<Jogo>> {
    let mut consulta = conn.prepare(
        "SELECT j.id, j.loja, j.titulo, j.instalado, j.favorito, j.ultima_partida, j.adicionado_em, j.tempo_jogado,
                j.capa, j.banner, j.logo, j.icone, j.cor, j.iniciar, j.argumentos, j.emulador, e.plataforma,
                j.descricao, j.generos, j.lancamento, j.nota, j.desenvolvedora, j.publicadora
         FROM jogos j LEFT JOIN emuladores e ON e.id = j.emulador
         ORDER BY j.titulo COLLATE NOCASE",
    )?;
    let absoluto = |rel: Option<String>| rel.map(|r| midia.join(r).to_string_lossy().into_owned());
    let linhas = consulta.query_map([], |r| {
        let loja: String = r.get(1)?;
        let manual = LOJAS_LOCAIS.contains(&loja.as_str());
        Ok(Jogo {
            id: r.get(0)?,
            titulo: r.get(2)?,
            instalado: r.get(3)?,
            favorito: r.get(4)?,
            ultima_partida: r.get(5)?,
            adicionado_em: r.get(6)?,
            tempo_jogado: r.get(7)?,
            capa: absoluto(r.get(8)?),
            banner: absoluto(r.get(9)?),
            logo: absoluto(r.get(10)?),
            icone: absoluto(r.get(11)?),
            cor: r.get(12)?,
            executavel: if manual { r.get(13)? } else { None },
            argumentos: if manual { r.get(14)? } else { None },
            emulador: r.get(15)?,
            plataforma: r.get(16)?,
            descricao: r.get(17)?,
            generos: r
                .get::<_, Option<String>>(18)?
                .map(|g| g.split('|').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
                .unwrap_or_default(),
            lancamento: r.get(19)?,
            nota: r.get(20)?,
            desenvolvedora: r.get(21)?,
            publicadora: r.get(22)?,
            loja,
        })
    })?;
    linhas.collect()
}

#[tauri::command]
pub fn listar_jogos(banco: State<'_, Banco>) -> Result<Vec<Jogo>, String> {
    listar(&*banco.conn()?, &banco.midia).map_err(erro)
}

/// Varre as lojas instaladas no PC (leitura de arquivos locais) e atualiza o banco.
#[tauri::command]
pub async fn importar_lojas(banco: State<'_, Banco>) -> Result<ResumoImportacao, String> {
    let programas = registro::programas();
    let steam = steam::instalados();
    let tem_steam = steam.is_some();
    let achados = [
        ("steam", steam),
        ("epic", epic::instalados()),
        ("gog", gog::instalados(&programas)),
        ("ea", ea::instalados(&programas)),
        ("ubisoft", ubisoft::instalados(&programas)),
        ("battlenet", battlenet::instalados(&programas)),
    ];
    let configs = {
        let mut conn = banco.conn()?;
        for (loja, jogos) in &achados {
            gravar(&mut conn, loja, None, jogos.as_deref().unwrap_or_default()).map_err(erro)?;
        }
        if tem_steam {
            aplicar_tempos_steam(&mut conn, &steam::tempos()).map_err(erro)?;
        }
        emuladores::configs(&conn).map_err(erro)?
    };
    let roms = emuladores::importar(&banco, configs)?;
    let lojas = achados.iter().map(|(loja, jogos)| (*loja, jogos.as_ref().map(Vec::len))).collect();
    Ok(ResumoImportacao { lojas, roms })
}

/// Roda um executável com a pasta dele como pasta de trabalho e os argumentos em texto cru (como num atalho).
fn executar(executavel: &str, argumentos: Option<&str>) -> Result<(), String> {
    let exe = PathBuf::from(executavel);
    let mut comando = std::process::Command::new(&exe);
    if let Some(pasta) = exe.parent() {
        comando.current_dir(pasta);
    }
    if let Some(args) = argumentos.filter(|a| !a.trim().is_empty()) {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            comando.raw_arg(args);
        }
        #[cfg(not(windows))]
        comando.args(args.split_whitespace());
    }
    comando.spawn().map(|_| ()).map_err(erro)
}

/// Abre o jogo (protocolo da loja, executável ou ROM no emulador), registra a partida e passa a vigiar os
/// processos da pasta do jogo (ou do emulador) para medir o tempo jogado.
#[tauri::command]
pub fn iniciar_jogo(app: AppHandle, banco: State<'_, Banco>, id: String) -> Result<(), String> {
    let conn = banco.conn()?;
    let (loja, iniciar, argumentos, pasta, emulador): (String, String, Option<String>, Option<String>, Option<i64>) =
        conn.query_row(
            "SELECT loja, iniciar, argumentos, pasta, emulador FROM jogos WHERE id = ?1 AND instalado = 1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .map_err(erro)?;

    if LOJAS_LOCAIS.contains(&loja.as_str()) {
        crate::entrada::permitir_foco();
        executar(&iniciar, argumentos.as_deref())?;
        // A janela vem para a frente; apps ainda ganham tela cheia (jogos cuidam da própria).
        let eh_app = loja == "app";
        crate::entrada::trazer_quando_abrir(PathBuf::from(&iniciar), move |janela| {
            if eh_app {
                crate::entrada::cobrir_monitor(janela);
            }
        });
    } else if let Some(emulador) = emulador {
        let (exe, args) = emuladores::comando_da_rom(&conn, emulador, &iniciar)?;
        executar(&exe, Some(&args))?;
    } else if iniciar.contains("://") {
        app.opener().open_url(iniciar, None::<&str>).map_err(erro)?;
    } else {
        // GOG, EA e Battle.net: executável do jogo ou do cliente, com os argumentos da loja.
        executar(&iniciar, argumentos.as_deref())?;
    }

    conn.execute("UPDATE jogos SET ultima_partida = ?1 WHERE id = ?2", params![agora(), id]).map_err(erro)?;
    if let Some(pasta) = pasta {
        sessao::vigiar(app.clone(), id, PathBuf::from(pasta), loja == "app");
    }
    Ok(())
}

/// Jogo não instalado: abre a loja na instalação (Steam), na página do jogo (GOG Galaxy) ou pelo próprio
/// link da loja, que oferece instalar (Epic, Ubisoft). Nas demais não há como.
#[tauri::command]
pub fn instalar_jogo(app: AppHandle, banco: State<'_, Banco>, id: String) -> Result<(), String> {
    let (loja, externo, iniciar): (String, String, String) = banco
        .conn()?
        .query_row("SELECT loja, externo, iniciar FROM jogos WHERE id = ?1 AND instalado = 0", params![id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .map_err(erro)?;
    let url = match loja.as_str() {
        "steam" => format!("steam://install/{externo}"),
        "gog" => format!("goggalaxy://openGameView/gog_{externo}"),
        "epic" | "ubisoft" => iniciar,
        _ => return Err("instalar-indisponivel".into()),
    };
    app.opener().open_url(url, None::<&str>).map_err(erro)
}

#[tauri::command]
pub fn definir_favorito(banco: State<'_, Banco>, id: String, favorito: bool) -> Result<(), String> {
    banco
        .conn()?
        .execute("UPDATE jogos SET favorito = ?1 WHERE id = ?2", params![favorito, id])
        .map_err(erro)?;
    Ok(())
}

fn validar_executavel(executavel: &str) -> Result<PathBuf, String> {
    let exe = PathBuf::from(executavel.trim());
    if !exe.is_file() {
        return Err("executavel-invalido".into());
    }
    Ok(exe)
}

/// Adiciona à mão um jogo ou, com `app`, um app (executável próprio). Devolve o id criado.
#[tauri::command]
pub fn adicionar_jogo_manual(
    banco: State<'_, Banco>,
    titulo: String,
    executavel: String,
    argumentos: Option<String>,
    app: Option<bool>,
) -> Result<String, String> {
    let exe = validar_executavel(&executavel)?;
    let loja = if app == Some(true) { "app" } else { "manual" };
    let externo = SystemTime::now().duration_since(UNIX_EPOCH).map_err(erro)?.as_millis().to_string();
    let id = format!("{loja}:{externo}");
    let pasta = exe.parent().map(|p| p.to_string_lossy().into_owned());
    banco
        .conn()?
        .execute(
            "INSERT INTO jogos (id, loja, externo, titulo, pasta, iniciar, argumentos, instalado, adicionado_em)
             VALUES (?1, ?8, ?2, ?3, ?4, ?5, ?6, 1, ?7)",
            params![id, externo, titulo.trim(), pasta, exe.to_string_lossy(), argumentos, agora(), loja],
        )
        .map_err(erro)?;
    Ok(id)
}

#[tauri::command]
pub fn editar_jogo_manual(
    banco: State<'_, Banco>,
    id: String,
    titulo: String,
    executavel: String,
    argumentos: Option<String>,
) -> Result<(), String> {
    let exe = validar_executavel(&executavel)?;
    let pasta = exe.parent().map(|p| p.to_string_lossy().into_owned());
    banco
        .conn()?
        .execute(
            &format!(
                "UPDATE jogos SET titulo = ?1, iniciar = ?2, argumentos = ?3, pasta = ?4, instalado = 1
             WHERE id = ?5 AND {SQL_LOCAL}"
            ),
            params![titulo.trim(), exe.to_string_lossy(), argumentos, pasta, id],
        )
        .map_err(erro)?;
    Ok(())
}

/// Tira um jogo manual ou app da biblioteca (o executável do usuário não é tocado; só as artes copiadas saem).
#[tauri::command]
pub fn remover_jogo(banco: State<'_, Banco>, id: String) -> Result<(), String> {
    let removidos = banco
        .conn()?
        .execute(&format!("DELETE FROM jogos WHERE id = ?1 AND {SQL_LOCAL}"), params![id])
        .map_err(erro)?;
    if removidos > 0 {
        let _ = std::fs::remove_dir_all(banco.midia.join(arte::pasta_do_jogo(&id)));
    }
    Ok(())
}

#[tauri::command]
pub fn ler_config(banco: State<'_, Banco>) -> Result<HashMap<String, String>, String> {
    let conn = banco.conn()?;
    let mut consulta = conn.prepare("SELECT chave, valor FROM config").map_err(erro)?;
    let pares = consulta
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(erro)?
        .collect::<rusqlite::Result<HashMap<String, String>>>()
        .map_err(erro)?;
    Ok(pares)
}

#[tauri::command]
pub fn gravar_config(banco: State<'_, Banco>, chave: String, valor: String) -> Result<(), String> {
    if !CHAVES_CONFIG.contains(&chave.as_str()) {
        return Err(format!("chave de configuração desconhecida: {chave}"));
    }
    banco
        .conn()?
        .execute(
            "INSERT INTO config (chave, valor) VALUES (?1, ?2) ON CONFLICT(chave) DO UPDATE SET valor = excluded.valor",
            params![chave, valor],
        )
        .map_err(erro)?;
    Ok(())
}

/// Dados de um jogo que os módulos de arte e de sessão consultam.
pub struct Ficha {
    pub loja: String,
    pub externo: String,
    pub titulo: String,
    pub sgdb_id: Option<i64>,
}

pub fn ficha(conn: &Connection, id: &str) -> Result<Ficha, String> {
    conn.query_row("SELECT loja, externo, titulo, sgdb_id FROM jogos WHERE id = ?1", params![id], |r| {
        Ok(Ficha { loja: r.get(0)?, externo: r.get(1)?, titulo: r.get(2)?, sgdb_id: r.get(3)? })
    })
    .optional()
    .map_err(erro)?
    .ok_or_else(|| "jogo não encontrado".to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn achado(externo: &str, titulo: &str) -> Encontrado {
        Encontrado { loja: "steam", externo: externo.into(), titulo: titulo.into(), pasta: None, iniciar: format!("steam://rungameid/{externo}"), argumentos: None }
    }

    fn banco_de_teste() -> Banco {
        abrir_em(Path::new(":memory:"), std::env::temp_dir().join("yurin-teste-midia")).unwrap()
    }

    #[test]
    fn reimportar_preserva_dados_e_marca_removidos() {
        let banco = banco_de_teste();
        let mut conn = banco.conn().unwrap();
        gravar(&mut conn, "steam", None, &[achado("1", "B"), achado("2", "a")]).unwrap();
        conn.execute("UPDATE jogos SET favorito = 1, tempo_jogado = 60 WHERE id = 'steam:1'", []).unwrap();
        gravar(&mut conn, "steam", None, &[achado("1", "B")]).unwrap();

        let jogos = listar(&conn, &banco.midia).unwrap();
        assert_eq!(jogos.iter().map(|j| j.titulo.as_str()).collect::<Vec<_>>(), ["a", "B"]);
        assert!(!jogos[0].instalado);
        assert!(jogos[1].instalado && jogos[1].favorito && jogos[1].tempo_jogado == 60);
        assert!(jogos[1].executavel.is_none());
    }

    #[test]
    fn tempo_da_steam_nunca_diminui_o_medido() {
        let banco = banco_de_teste();
        let mut conn = banco.conn().unwrap();
        gravar(&mut conn, "steam", None, &[achado("1", "A"), achado("2", "B")]).unwrap();
        conn.execute("UPDATE jogos SET tempo_jogado = 7200, ultima_partida = 500 WHERE id = 'steam:1'", []).unwrap();
        let tempos = [
            steam::Tempo { appid: "1".into(), segundos: 60, ultima: Some(900) },
            steam::Tempo { appid: "2".into(), segundos: 600, ultima: None },
            steam::Tempo { appid: "3".into(), segundos: 60, ultima: None },
        ];
        aplicar_tempos_steam(&mut conn, &tempos).unwrap();

        let jogos = listar(&conn, &banco.midia).unwrap();
        assert_eq!((jogos[0].tempo_jogado, jogos[0].ultima_partida), (7200, Some(900)));
        assert_eq!((jogos[1].tempo_jogado, jogos[1].ultima_partida), (600, None));
    }
}
