//! Emuladores: perfis prontos e personalizados (executável + argumentos com `{rom}`) e as ROMs achadas
//! na pasta de cada plataforma. As ROMs entram na tabela `jogos` com loja `rom` e a coluna `emulador`.

use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

use super::{arte, erro, gravar, Banco, Encontrado};

/// Perfil pronto: sugere argumentos e extensões para um emulador e uma plataforma.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Perfil {
    id: &'static str,
    emulador: &'static str,
    plataforma: &'static str,
    /// Nome usual do executável, para o usuário saber o que procurar.
    executavel: &'static str,
    argumentos: &'static str,
    extensoes: &'static str,
}

const fn perfil(
    id: &'static str,
    emulador: &'static str,
    plataforma: &'static str,
    executavel: &'static str,
    argumentos: &'static str,
    extensoes: &'static str,
) -> Perfil {
    Perfil { id, emulador, plataforma, executavel, argumentos, extensoes }
}

/// Perfis prontos. Nomes de emulador e plataforma são nomes próprios, por isso ficam aqui e não na tradução.
/// Argumentos de RetroArch apontam o núcleo relativo à pasta do executável (a pasta de trabalho ao abrir).
const PERFIS: &[Perfil] = &[
    perfil("retroarch-nes", "RetroArch", "NES", "retroarch.exe", r#"-f -L "cores\mesen_libretro.dll" {rom}"#, "nes, fds, unf, zip"),
    perfil("retroarch-snes", "RetroArch", "Super Nintendo", "retroarch.exe", r#"-f -L "cores\snes9x_libretro.dll" {rom}"#, "sfc, smc, zip"),
    perfil("retroarch-n64", "RetroArch", "Nintendo 64", "retroarch.exe", r#"-f -L "cores\mupen64plus_next_libretro.dll" {rom}"#, "z64, n64, v64, zip"),
    perfil("retroarch-gba", "RetroArch", "Game Boy Advance", "retroarch.exe", r#"-f -L "cores\mgba_libretro.dll" {rom}"#, "gba, gb, gbc, zip"),
    perfil("retroarch-md", "RetroArch", "Mega Drive", "retroarch.exe", r#"-f -L "cores\genesis_plus_gx_libretro.dll" {rom}"#, "md, gen, bin, smd, zip"),
    perfil("duckstation", "DuckStation", "PlayStation", "duckstation-qt-x64-ReleaseLTCG.exe", "-batch -fullscreen -- {rom}", "cue, chd, m3u, pbp, iso"),
    perfil("pcsx2", "PCSX2", "PlayStation 2", "pcsx2-qt.exe", "-batch -fullscreen -- {rom}", "iso, chd, cso, gz"),
    perfil("rpcs3", "RPCS3", "PlayStation 3", "rpcs3.exe", "--no-gui --fullscreen {rom}", "eboot.bin, iso"),
    perfil("ppsspp", "PPSSPP", "PSP", "PPSSPPWindows64.exe", "--fullscreen --pause-menu-exit {rom}", "iso, cso, chd, pbp"),
    perfil("dolphin", "Dolphin", "GameCube / Wii", "Dolphin.exe", "-b -e {rom}", "iso, gcm, rvz, wia, gcz, wbfs, ciso, wad"),
    perfil("cemu", "Cemu", "Wii U", "Cemu.exe", "-f -g {rom}", "wua, wud, wux, rpx"),
    perfil("melonds", "melonDS", "Nintendo DS", "melonDS.exe", "-f {rom}", "nds, srl, dsi"),
    perfil("azahar", "Azahar", "Nintendo 3DS", "azahar.exe", "-f {rom}", "3ds, cci, cxi, 3dsx"),
    perfil("mgba", "mGBA", "Game Boy Advance", "mGBA.exe", "-f {rom}", "gba, gb, gbc"),
    perfil("xemu", "xemu", "Xbox", "xemu.exe", "-full-screen -dvd_path {rom}", "iso"),
];

/// Id do perfil sem modelo pronto: o usuário escreve tudo.
const PERSONALIZADO: &str = "personalizado";

/// Até quantas pastas abaixo da pasta de ROMs a varredura desce (jogos de PS3 ficam em `X\PS3_GAME\USRDIR`).
const PROFUNDIDADE: usize = 4;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Emulador {
    id: i64,
    perfil: String,
    plataforma: String,
    executavel: String,
    argumentos: String,
    pasta_roms: String,
    extensoes: String,
    /// ROMs encontradas na última varredura.
    roms: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DadosEmulador {
    perfil: String,
    plataforma: String,
    executavel: String,
    argumentos: String,
    pasta_roms: String,
    extensoes: String,
}

/// Configuração mínima para varrer e abrir as ROMs de um emulador.
pub struct Config {
    pub id: i64,
    pub executavel: String,
    pub pasta_roms: String,
    pub extensoes: String,
}

fn validar(dados: &DadosEmulador) -> Result<(), String> {
    if !Path::new(dados.executavel.trim()).is_file() {
        return Err("executavel-invalido".into());
    }
    if !Path::new(dados.pasta_roms.trim()).is_dir() {
        return Err("pasta-invalida".into());
    }
    if dados.plataforma.trim().is_empty() {
        return Err("falta-plataforma".into());
    }
    if regras(&dados.extensoes).is_empty() {
        return Err("sem-extensoes".into());
    }
    if dados.perfil != PERSONALIZADO && !PERFIS.iter().any(|p| p.id == dados.perfil) {
        return Err(format!("perfil desconhecido: {}", dados.perfil));
    }
    Ok(())
}

/// "iso, .CHD; eboot.bin" → ["iso", "chd", "eboot.bin"]. Regra com ponto casa o nome inteiro do arquivo.
fn regras(extensoes: &str) -> Vec<String> {
    extensoes
        .split([',', ';', ' '])
        .map(|e| e.trim().trim_start_matches('.').to_lowercase())
        .filter(|e| !e.is_empty())
        .collect()
}

fn casa(nome: &str, regras: &[String]) -> bool {
    let nome = nome.to_lowercase();
    regras.iter().any(|r| if r.contains('.') { nome == *r } else { nome.ends_with(&format!(".{r}")) })
}

fn varrer(pasta: &Path, regras: &[String], profundidade: usize, achados: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(pasta) else { return };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let Ok(tipo) = entrada.file_type() else { continue };
        if tipo.is_dir() {
            if profundidade > 0 {
                varrer(&caminho, regras, profundidade - 1, achados);
            }
        } else if casa(&entrada.file_name().to_string_lossy(), regras) {
            achados.push(caminho);
        }
    }
}

/// Tira marcações de dump como "(USA)", "[!]" e "(Rev 1)"; mantém as de disco, que separam discos do mesmo jogo.
fn limpar_titulo(nome: &str) -> String {
    let mut saida = String::new();
    let mut grupo: Option<(char, String)> = None;
    for c in nome.chars() {
        match (&mut grupo, c) {
            (None, '(' | '[') => grupo = Some((c, String::from(c))),
            (Some((abre, texto)), _) => {
                texto.push(c);
                if (*abre == '(' && c == ')') || (*abre == '[' && c == ']') {
                    let minusculo = texto.to_lowercase();
                    if ["disc", "disk", "disco"].iter().any(|d| minusculo.contains(d)) {
                        saida.push_str(texto);
                    }
                    grupo = None;
                }
            }
            (None, _) => saida.push(c),
        }
    }
    if let Some((_, texto)) = grupo {
        saida.push_str(&texto);
    }
    let limpo = saida.replace('_', " ").split_whitespace().collect::<Vec<_>>().join(" ");
    if limpo.is_empty() { nome.trim().to_string() } else { limpo }
}

/// Nome do jogo pela ROM. `EBOOT.BIN` (PS3) usa a pasta do jogo, acima de `PS3_GAME\USRDIR`.
fn titulo_da_rom(caminho: &Path) -> String {
    let nome = caminho.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    if nome.eq_ignore_ascii_case("eboot") {
        let pasta = caminho
            .ancestors()
            .skip(1)
            .filter_map(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .find(|n| !n.eq_ignore_ascii_case("usrdir") && !n.eq_ignore_ascii_case("ps3_game"));
        if let Some(pasta) = pasta {
            return limpar_titulo(&pasta);
        }
    }
    limpar_titulo(&nome)
}

/// ROMs de um emulador como jogos: o id leva o emulador e o caminho relativo à pasta de ROMs.
pub fn roms(config: &Config) -> Vec<Encontrado> {
    let raiz = PathBuf::from(&config.pasta_roms);
    let mut caminhos = Vec::new();
    varrer(&raiz, &regras(&config.extensoes), PROFUNDIDADE, &mut caminhos);
    caminhos.sort();
    let pasta_emulador = Path::new(&config.executavel).parent().map(|p| p.to_string_lossy().into_owned());
    caminhos
        .into_iter()
        .map(|caminho| {
            let relativo = caminho.strip_prefix(&raiz).unwrap_or(&caminho).to_string_lossy().replace('\\', "/");
            Encontrado {
                loja: "rom",
                externo: format!("{}:{relativo}", config.id),
                titulo: titulo_da_rom(&caminho),
                pasta: pasta_emulador.clone(),
                iniciar: caminho.to_string_lossy().into_owned(),
                argumentos: None,
            }
        })
        .collect()
}

pub fn configs(conn: &Connection) -> rusqlite::Result<Vec<Config>> {
    let mut consulta = conn.prepare("SELECT id, executavel, pasta_roms, extensoes FROM emuladores")?;
    let linhas = consulta.query_map([], |r| {
        Ok(Config { id: r.get(0)?, executavel: r.get(1)?, pasta_roms: r.get(2)?, extensoes: r.get(3)? })
    })?;
    linhas.collect()
}

fn config(conn: &Connection, id: i64) -> Result<Config, String> {
    conn.query_row("SELECT id, executavel, pasta_roms, extensoes FROM emuladores WHERE id = ?1", params![id], |r| {
        Ok(Config { id: r.get(0)?, executavel: r.get(1)?, pasta_roms: r.get(2)?, extensoes: r.get(3)? })
    })
    .map_err(erro)
}

/// Varre as pastas e grava as ROMs. A varredura roda sem o banco travado. Devolve quantas achou.
pub fn importar(banco: &Banco, configs: Vec<Config>) -> Result<usize, String> {
    let achados: Vec<(i64, Vec<Encontrado>)> = configs.iter().map(|c| (c.id, roms(c))).collect();
    let mut conn = banco.conn()?;
    let mut total = 0;
    for (id, roms) in &achados {
        gravar(&mut conn, "rom", Some(*id), roms).map_err(erro)?;
        total += roms.len();
    }
    Ok(total)
}

/// Argumentos do emulador para uma ROM: `{rom}` vira o caminho entre aspas; sem `{rom}`, o caminho vai no fim.
pub fn montar_argumentos(modelo: &str, rom: &str) -> String {
    let rom = format!("\"{rom}\"");
    if modelo.contains("{rom}") {
        modelo.replace("{rom}", &rom)
    } else if modelo.trim().is_empty() {
        rom
    } else {
        format!("{} {rom}", modelo.trim())
    }
}

/// Executável e argumentos para abrir uma ROM.
pub fn comando_da_rom(conn: &Connection, emulador: i64, rom: &str) -> Result<(String, String), String> {
    let (executavel, modelo): (String, String) = conn
        .query_row("SELECT executavel, argumentos FROM emuladores WHERE id = ?1", params![emulador], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(erro)?;
    if !Path::new(&executavel).is_file() {
        return Err("executavel-invalido".into());
    }
    Ok((executavel, montar_argumentos(&modelo, rom)))
}

fn listar(conn: &Connection) -> rusqlite::Result<Vec<Emulador>> {
    let mut consulta = conn.prepare(
        "SELECT e.id, e.perfil, e.plataforma, e.executavel, e.argumentos, e.pasta_roms, e.extensoes,
                (SELECT COUNT(*) FROM jogos j WHERE j.emulador = e.id AND j.instalado = 1)
         FROM emuladores e ORDER BY e.plataforma COLLATE NOCASE",
    )?;
    let linhas = consulta.query_map([], |r| {
        Ok(Emulador {
            id: r.get(0)?,
            perfil: r.get(1)?,
            plataforma: r.get(2)?,
            executavel: r.get(3)?,
            argumentos: r.get(4)?,
            pasta_roms: r.get(5)?,
            extensoes: r.get(6)?,
            roms: r.get(7)?,
        })
    })?;
    linhas.collect()
}

#[tauri::command]
pub fn perfis_emulador() -> &'static [Perfil] {
    PERFIS
}

#[tauri::command]
pub fn listar_emuladores(banco: State<'_, Banco>) -> Result<Vec<Emulador>, String> {
    listar(&*banco.conn()?).map_err(erro)
}

/// Cadastra o emulador e já varre a pasta de ROMs. Devolve o id criado.
#[tauri::command]
pub async fn adicionar_emulador(banco: State<'_, Banco>, dados: DadosEmulador) -> Result<i64, String> {
    validar(&dados)?;
    let id = {
        let conn = banco.conn()?;
        conn.execute(
            "INSERT INTO emuladores (perfil, plataforma, executavel, argumentos, pasta_roms, extensoes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                dados.perfil,
                dados.plataforma.trim(),
                dados.executavel.trim(),
                dados.argumentos.trim(),
                dados.pasta_roms.trim(),
                dados.extensoes.trim()
            ],
        )
        .map_err(erro)?;
        conn.last_insert_rowid()
    };
    let config = config(&*banco.conn()?, id)?;
    importar(&banco, vec![config])?;
    Ok(id)
}

/// Atualiza o emulador e varre de novo a pasta. ROMs que sumiram ficam como não instaladas (como nas lojas).
#[tauri::command]
pub async fn editar_emulador(banco: State<'_, Banco>, id: i64, dados: DadosEmulador) -> Result<(), String> {
    validar(&dados)?;
    let config = {
        let conn = banco.conn()?;
        conn.execute(
            "UPDATE emuladores SET perfil = ?1, plataforma = ?2, executavel = ?3, argumentos = ?4, pasta_roms = ?5,
                extensoes = ?6 WHERE id = ?7",
            params![
                dados.perfil,
                dados.plataforma.trim(),
                dados.executavel.trim(),
                dados.argumentos.trim(),
                dados.pasta_roms.trim(),
                dados.extensoes.trim(),
                id
            ],
        )
        .map_err(erro)?;
        config(&conn, id)?
    };
    importar(&banco, vec![config])?;
    Ok(())
}

/// Tira o emulador e as ROMs dele da biblioteca. Os arquivos do usuário (emulador e ROMs) não são tocados;
/// só saem as artes copiadas para a pasta de mídia.
#[tauri::command]
pub fn remover_emulador(banco: State<'_, Banco>, id: i64) -> Result<(), String> {
    let mut conn = banco.conn()?;
    let tx = conn.transaction().map_err(erro)?;
    let ids: Vec<String> = {
        let mut consulta = tx.prepare("SELECT id FROM jogos WHERE emulador = ?1").map_err(erro)?;
        let linhas = consulta.query_map(params![id], |r| r.get(0)).map_err(erro)?;
        linhas.collect::<rusqlite::Result<_>>().map_err(erro)?
    };
    tx.execute("DELETE FROM jogos WHERE emulador = ?1", params![id]).map_err(erro)?;
    tx.execute("DELETE FROM emuladores WHERE id = ?1", params![id]).map_err(erro)?;
    tx.commit().map_err(erro)?;
    for jogo in ids {
        let _ = std::fs::remove_dir_all(banco.midia.join(arte::pasta_do_jogo(&jogo)));
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn regras_e_nomes() {
        let r = regras("iso, .CHD; eboot.bin");
        assert_eq!(r, ["iso", "chd", "eboot.bin"]);
        assert!(casa("Jogo.ISO", &r) && casa("EBOOT.BIN", &r));
        assert!(!casa("dados.bin", &r) && !casa("iso", &r));
    }

    #[test]
    fn titulo_sem_marcacoes() {
        assert_eq!(limpar_titulo("Super Mario World (USA) [!]"), "Super Mario World");
        assert_eq!(limpar_titulo("Final Fantasy VII (USA) (Disc 1)"), "Final Fantasy VII (Disc 1)");
        assert_eq!(limpar_titulo("chrono_trigger"), "chrono trigger");
        assert_eq!(limpar_titulo("(Beta)"), "(Beta)");
        let ps3 = Path::new(r"D:\PS3\Demon's Souls [BLUS30443]\PS3_GAME\USRDIR\EBOOT.BIN");
        assert_eq!(titulo_da_rom(ps3), "Demon's Souls");
    }

    #[test]
    fn argumentos_com_rom() {
        assert_eq!(montar_argumentos("-b -e {rom}", r"C:\r\a b.iso"), r#"-b -e "C:\r\a b.iso""#);
        assert_eq!(montar_argumentos("-f", "x.gba"), r#"-f "x.gba""#);
        assert_eq!(montar_argumentos("  ", "x.gba"), r#""x.gba""#);
    }

    #[test]
    fn varre_pasta_e_grava_por_emulador() {
        let raiz = std::env::temp_dir().join(format!("yurin-teste-roms-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(raiz.join("sub")).unwrap();
        for nome in ["A (USA).sfc", "sub/B.smc", "leia.txt"] {
            std::fs::write(raiz.join(nome), b"").unwrap();
        }
        let config = |id| Config {
            id,
            executavel: r"C:\Emu\emu.exe".into(),
            pasta_roms: raiz.to_string_lossy().into_owned(),
            extensoes: "sfc, smc".into(),
        };
        let achados = roms(&config(1));
        assert_eq!(achados.iter().map(|r| r.titulo.as_str()).collect::<Vec<_>>(), ["A", "B"]);
        assert_eq!(achados[1].externo, "1:sub/B.smc");
        assert_eq!(achados[0].pasta.as_deref(), Some(r"C:\Emu"));

        let banco = super::super::abrir_em(Path::new(":memory:"), std::env::temp_dir().join("yurin-teste-midia")).unwrap();
        let mut conn = banco.conn().unwrap();
        gravar(&mut conn, "rom", Some(1), &achados).unwrap();
        gravar(&mut conn, "rom", Some(2), &roms(&config(2))).unwrap();
        // Revarrer o emulador 1 sem ROMs não mexe nas do 2.
        gravar(&mut conn, "rom", Some(1), &[]).unwrap();
        let instalados: i64 =
            conn.query_row("SELECT COUNT(*) FROM jogos WHERE instalado = 1 AND emulador = 2", [], |r| r.get(0)).unwrap();
        assert_eq!(instalados, 2);
        let _ = std::fs::remove_dir_all(&raiz);
    }

    #[test]
    fn perfis_validos() {
        for p in PERFIS {
            assert!(p.argumentos.contains("{rom}"), "{}", p.id);
            assert!(!regras(p.extensoes).is_empty(), "{}", p.id);
        }
        let ids: std::collections::HashSet<_> = PERFIS.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), PERFIS.len());
    }
}
