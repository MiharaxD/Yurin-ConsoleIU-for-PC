//! Aba Arquivos: navegar pelas pastas, abrir, copiar, mover, renomear, criar pasta, mandar para a
//! Lixeira e extrair .zip/.7z. Copiar, mover e a Lixeira passam pelo `IFileOperation` do Windows (o
//! mesmo motor do Explorer: nomes repetidos ganham " - Cópia", mover entre discos funciona). Nada é
//! apagado em definitivo: a Lixeira só é usada em discos fixos, e um item que não iria para ela tem a
//! exclusão cancelada (`SoLixeira`).

use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::biblioteca::erro;

/// Item de uma pasta.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub nome: String,
    pub caminho: String,
    pub pasta: bool,
    /// Bytes (0 nas pastas).
    pub tamanho: u64,
    /// Segundos desde 1970 (UTC); `None` se o Windows não informar.
    pub modificado: Option<i64>,
    pub oculto: bool,
}

/// Ponto de partida: pastas do usuário e discos.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Local {
    /// `documentos`, `downloads`… para as pastas do usuário (a UI traduz); `disco` para unidades.
    pub tipo: String,
    /// Rótulo do volume nos discos (pode ser vazio).
    pub nome: String,
    pub caminho: String,
    /// Só discos: bytes livres e totais.
    pub livre: Option<u64>,
    pub total: Option<u64>,
}

/// Caracteres que o Windows recusa em nomes, além dos de controle.
const PROIBIDOS: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
const RESERVADOS: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2",
    "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Nome de arquivo ou pasta aceito pelo Windows (sem caminho), já sem espaços nas pontas.
pub fn nome_valido(nome: &str) -> Option<&str> {
    let nome = nome.trim();
    let base = nome.split('.').next().unwrap_or("").to_ascii_uppercase();
    let ok = !nome.is_empty()
        && nome.len() <= 255
        && nome != "."
        && nome != ".."
        && !nome.ends_with('.')
        && !nome.chars().any(|c| c.is_control() || PROIBIDOS.contains(&c))
        && !RESERVADOS.contains(&base.as_str());
    ok.then_some(nome)
}

/// Caminho absoluto e sem `..` vindo da interface.
fn caminho_absoluto(texto: &str) -> Result<PathBuf, String> {
    let caminho = PathBuf::from(texto.trim());
    if !caminho.is_absolute() || caminho.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("caminho-invalido".into());
    }
    Ok(caminho)
}

fn existente(texto: &str) -> Result<PathBuf, String> {
    let caminho = caminho_absoluto(texto)?;
    if !caminho.exists() {
        return Err("arquivo-sumiu".into());
    }
    Ok(caminho)
}

fn pasta_existente(texto: &str) -> Result<PathBuf, String> {
    let caminho = caminho_absoluto(texto)?;
    if !caminho.is_dir() {
        return Err("pasta-invalida".into());
    }
    Ok(caminho)
}

/// `destino` é a própria `origem` ou fica dentro dela (copiar uma pasta para dentro de si mesma).
fn dentro_de(destino: &Path, origem: &Path) -> bool {
    let normalizar = |p: &Path| p.to_string_lossy().trim_end_matches('\\').to_lowercase();
    let (d, o) = (normalizar(destino), normalizar(origem));
    d == o || d.starts_with(&format!("{o}\\"))
}

#[cfg(windows)]
fn oculto(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN: u32 = 0x2;
    const SYSTEM: u32 = 0x4;
    meta.file_attributes() & (HIDDEN | SYSTEM) != 0
}

#[cfg(not(windows))]
fn oculto(_: &std::fs::Metadata) -> bool {
    false
}

/// Itens da pasta: pastas primeiro, depois arquivos, cada grupo por nome (sem diferenciar maiúsculas).
pub fn ler_pasta(pasta: &Path, mostrar_ocultos: bool) -> Result<Vec<Item>, String> {
    let leitura = std::fs::read_dir(pasta).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => "sem-permissao".to_string(),
        std::io::ErrorKind::NotFound => "pasta-invalida".to_string(),
        _ => erro(e),
    })?;
    let mut itens: Vec<Item> = leitura
        .filter_map(Result::ok)
        .filter_map(|entrada| {
            // `metadata` segue atalhos simbólicos; se o alvo sumiu, fica o do próprio link.
            let meta = entrada.metadata().ok()?;
            let caminho = entrada.path();
            let meta_alvo = std::fs::metadata(&caminho).unwrap_or(meta.clone());
            let oculto = oculto(&meta);
            if oculto && !mostrar_ocultos {
                return None;
            }
            Some(Item {
                nome: entrada.file_name().to_string_lossy().into_owned(),
                caminho: caminho.to_string_lossy().into_owned(),
                pasta: meta_alvo.is_dir(),
                tamanho: if meta_alvo.is_dir() { 0 } else { meta_alvo.len() },
                modificado: meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64),
                oculto,
            })
        })
        .collect();
    itens.sort_by(|a, b| b.pasta.cmp(&a.pasta).then_with(|| a.nome.to_lowercase().cmp(&b.nome.to_lowercase())));
    Ok(itens)
}

/// `pasta\nome`, ou `pasta\nome (2)`, `(3)`… se já existir.
pub fn nome_livre(pasta: &Path, nome: &str) -> PathBuf {
    let primeiro = pasta.join(nome);
    if !primeiro.exists() {
        return primeiro;
    }
    (2..).map(|n| pasta.join(format!("{nome} ({n})"))).find(|p| !p.exists()).expect("sequência infinita")
}

/// Extrai .zip ou .7z numa pasta nova ao lado do arquivo (com o nome dele); devolve a pasta.
pub fn extrair_arquivo(arquivo: &Path) -> Result<PathBuf, String> {
    let extensao = arquivo.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if extensao != "zip" && extensao != "7z" {
        return Err("compactado-nao-suportado".into());
    }
    let pai = arquivo.parent().ok_or_else(|| "caminho-invalido".to_string())?;
    let nome = arquivo.file_stem().map(|s| s.to_string_lossy().trim().to_string()).filter(|s| !s.is_empty());
    let destino = nome_livre(pai, nome.as_deref().unwrap_or("extraido"));
    std::fs::create_dir(&destino).map_err(erro)?;
    // Os dois extratores recusam nomes com `..` ou caminho absoluto (nada sai da pasta de destino).
    let resultado = if extensao == "zip" {
        std::fs::File::open(arquivo)
            .map_err(erro)
            .and_then(|f| zip::ZipArchive::new(f).map_err(|_| "compactado-invalido".to_string()))
            .and_then(|mut zip| zip.extract(&destino).map_err(erro))
    } else {
        sevenz_rust2::decompress_file(arquivo, &destino).map_err(|e| match e {
            sevenz_rust2::Error::PasswordRequired | sevenz_rust2::Error::MaybeBadPassword(_) => "compactado-senha".to_string(),
            outro => erro(outro),
        })
    };
    if let Err(e) = resultado {
        // A pasta acabou de ser criada pelo Yurin; se ficou vazia, sai. Com algo dentro, fica para o usuário ver.
        let _ = std::fs::remove_dir(&destino);
        return Err(e);
    }
    Ok(destino)
}

// ---------- Comandos ----------

#[tauri::command]
pub async fn listar_pasta(caminho: String, ocultos: bool) -> Result<Vec<Item>, String> {
    let pasta = pasta_existente(&caminho)?;
    tauri::async_runtime::spawn_blocking(move || ler_pasta(&pasta, ocultos)).await.map_err(erro)?
}

#[tauri::command]
pub fn locais_arquivos() -> Vec<Local> {
    let mut locais = pastas_do_usuario();
    locais.extend(discos());
    locais
}

/// Abre com o programa padrão do Windows (executáveis rodam).
#[tauri::command]
pub fn abrir_arquivo(app: AppHandle, caminho: String) -> Result<(), String> {
    let caminho = existente(&caminho)?;
    app.opener().open_path(caminho.to_string_lossy(), None::<&str>).map_err(erro)
}

#[tauri::command]
pub fn criar_pasta(pai: String, nome: String) -> Result<String, String> {
    let pai = pasta_existente(&pai)?;
    let nome = nome_valido(&nome).ok_or_else(|| "nome-invalido".to_string())?;
    let nova = pai.join(nome);
    if nova.exists() {
        return Err("nome-existe".into());
    }
    std::fs::create_dir(&nova).map_err(erro)?;
    Ok(nova.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn renomear(caminho: String, nome: String) -> Result<String, String> {
    let atual = existente(&caminho)?;
    let nome = nome_valido(&nome).ok_or_else(|| "nome-invalido".to_string())?;
    let pai = atual.parent().ok_or_else(|| "caminho-invalido".to_string())?;
    let novo = pai.join(nome);
    // Só mudar maiúsculas ("foto.JPG" → "foto.jpg") é o mesmo arquivo no Windows: deixa passar.
    let mesmo = novo.to_string_lossy().to_lowercase() == atual.to_string_lossy().to_lowercase();
    if novo.exists() && !mesmo {
        return Err("nome-existe".into());
    }
    std::fs::rename(&atual, &novo).map_err(erro)?;
    Ok(novo.to_string_lossy().into_owned())
}

/// Copia ou move (`mover`) os itens para a pasta `destino`.
#[tauri::command]
pub async fn colar(origens: Vec<String>, destino: String, mover: bool) -> Result<(), String> {
    let destino = pasta_existente(&destino)?;
    let origens = origens.iter().map(|o| existente(o)).collect::<Result<Vec<_>, _>>()?;
    if origens.iter().any(|o| o.is_dir() && dentro_de(&destino, o)) {
        return Err("destino-dentro".into());
    }
    if mover && origens.iter().all(|o| o.parent() == Some(destino.as_path())) {
        return Ok(()); // já estão aqui
    }
    tauri::async_runtime::spawn_blocking(move || so::colar(&origens, &destino, mover)).await.map_err(erro)?
}

/// Manda para a Lixeira; nunca apaga em definitivo.
#[tauri::command]
pub async fn para_lixeira(caminhos: Vec<String>) -> Result<(), String> {
    let caminhos = caminhos.iter().map(|c| existente(c)).collect::<Result<Vec<_>, _>>()?;
    if !caminhos.iter().all(|c| so::tem_lixeira(c)) {
        return Err("sem-lixeira".into());
    }
    tauri::async_runtime::spawn_blocking(move || so::para_lixeira(&caminhos)).await.map_err(erro)?
}

#[tauri::command]
pub async fn extrair(caminho: String) -> Result<String, String> {
    let arquivo = existente(&caminho)?;
    tauri::async_runtime::spawn_blocking(move || extrair_arquivo(&arquivo).map(|p| p.to_string_lossy().into_owned()))
        .await
        .map_err(erro)?
}

// ---------- Windows ----------

#[cfg(windows)]
fn pastas_do_usuario() -> Vec<Local> {
    so::pastas_conhecidas()
}

#[cfg(not(windows))]
fn pastas_do_usuario() -> Vec<Local> {
    Vec::new()
}

#[cfg(windows)]
fn discos() -> Vec<Local> {
    so::discos()
}

#[cfg(not(windows))]
fn discos() -> Vec<Local> {
    Vec::new()
}

#[cfg(windows)]
mod so {
    use std::path::{Path, PathBuf};

    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    use windows::core::{Ref, HRESULT, HSTRING, PCWSTR};
    use windows::Win32::Foundation::E_ABORT;
    use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
        COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::UI::Shell::{
        FileOperation, IFileOperation, IFileOperationProgressSink, IFileOperationProgressSink_Impl, IShellItem, SHCreateItemFromParsingName, SHGetKnownFolderPath, FOFX_RECYCLEONDELETE,
        FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOCONFIRMMKDIR, FOF_NOERRORUI, FOF_RENAMEONCOLLISION, FOF_SILENT,
        FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures,
        FOLDERID_Videos, KNOWN_FOLDER_FLAG, TSF_DELETE_RECYCLE_IF_POSSIBLE,
    };

    use super::Local;

    /// `DRIVE_FIXED` em `GetDriveTypeW`: só discos fixos têm Lixeira (pendrive e rede apagariam direto).
    const DRIVE_FIXED: u32 = 3;
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_CDROM: u32 = 5;

    /// `IFileOperation` exige thread STA; os comandos rodam fora da thread principal.
    fn em_thread_sta<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
        std::thread::spawn(move || {
            // SAFETY: inicia e encerra o COM nesta thread, que só existe para esta chamada.
            let iniciou = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.is_ok();
            let resultado = f();
            if iniciou {
                unsafe { CoUninitialize() };
            }
            resultado
        })
        .join()
        .map_err(|_| "falha-sistema".to_string())?
    }

    fn item(caminho: &Path) -> Result<IShellItem, String> {
        let texto = HSTRING::from(caminho.as_os_str());
        // SAFETY: o HSTRING vive até o fim da chamada.
        unsafe { SHCreateItemFromParsingName(&texto, None) }.map_err(|_| "arquivo-sumiu".to_string())
    }

    /// Cria a operação, deixa `preparar` enfileirar os itens e executa. Cancelada pelo usuário (aviso do
    /// Windows) vira `operacao-cancelada`.
    fn executar(flags: u32, preparar: impl FnOnce(&IFileOperation) -> Result<(), String>) -> Result<(), String> {
        // SAFETY: chamadas COM numa thread STA iniciada por `em_thread_sta`.
        unsafe {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL).map_err(|_| "falha-sistema")?;
            op.SetOperationFlags(windows::Win32::UI::Shell::FILEOPERATION_FLAGS(flags)).map_err(|_| "falha-sistema")?;
            preparar(&op)?;
            let falhou = op.PerformOperations().is_err();
            if op.GetAnyOperationsAborted().map(|b| b.as_bool()).unwrap_or(false) {
                return Err("operacao-cancelada".into());
            }
            if falhou {
                return Err("operacao-falhou".into());
            }
        }
        Ok(())
    }

    pub fn colar(origens: &[PathBuf], destino: &Path, mover: bool) -> Result<(), String> {
        let (origens, destino) = (origens.to_vec(), destino.to_path_buf());
        em_thread_sta(move || {
            let flags = FOF_NOCONFIRMATION.0 | FOF_NOCONFIRMMKDIR.0 | FOF_NOERRORUI.0 | FOF_SILENT.0 | FOF_RENAMEONCOLLISION.0
                | FOF_ALLOWUNDO.0;
            executar(flags, |op| {
                let pasta = item(&destino)?;
                for origem in &origens {
                    let it = item(origem)?;
                    // SAFETY: itens e operação válidos nesta thread.
                    let r = unsafe {
                        if mover {
                            op.MoveItem(&it, &pasta, PCWSTR::null(), None)
                        } else {
                            op.CopyItem(&it, &pasta, PCWSTR::null(), None)
                        }
                    };
                    r.map_err(|_| "operacao-falhou".to_string())?;
                }
                Ok(())
            })
        })
    }

    pub fn para_lixeira(caminhos: &[PathBuf]) -> Result<(), String> {
        let caminhos = caminhos.to_vec();
        em_thread_sta(move || {
            let vetado = Arc::new(AtomicBool::new(false));
            let sentinela: IFileOperationProgressSink = SoLixeira { vetado: vetado.clone() }.into();
            let flags = FOF_ALLOWUNDO.0 | FOFX_RECYCLEONDELETE.0 | FOF_NOCONFIRMATION.0 | FOF_NOERRORUI.0 | FOF_SILENT.0;
            let resultado = executar(flags, |op| {
                // SAFETY: sentinela e operação válidas nesta thread.
                unsafe { op.Advise(&sentinela) }.map_err(|_| "falha-sistema".to_string())?;
                for caminho in &caminhos {
                    let it = item(caminho)?;
                    // SAFETY: item e operação válidos nesta thread.
                    unsafe { op.DeleteItem(&it, Some(&sentinela)) }.map_err(|_| "operacao-falhou".to_string())?;
                }
                Ok(())
            });
            if vetado.load(Ordering::SeqCst) {
                return Err("nao-cabe-na-lixeira".into());
            }
            resultado
        })
    }

    /// Cancela a exclusão de qualquer item que o Windows não mandaria para a Lixeira (grande demais,
    /// Lixeira desligada ou cheia): sem a marca `TSF_DELETE_RECYCLE_IF_POSSIBLE`, ele seria apagado de vez.
    #[windows::core::implement(IFileOperationProgressSink)]
    struct SoLixeira {
        vetado: Arc<AtomicBool>,
    }

    #[allow(non_snake_case)]
    impl IFileOperationProgressSink_Impl for SoLixeira_Impl {
        fn PreDeleteItem(&self, dwflags: u32, _: Ref<IShellItem>) -> windows::core::Result<()> {
            if dwflags & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 == 0 {
                self.vetado.store(true, Ordering::SeqCst);
                return Err(E_ABORT.into());
            }
            Ok(())
        }
        fn StartOperations(&self) -> windows::core::Result<()> { Ok(()) }
        fn FinishOperations(&self, _: HRESULT) -> windows::core::Result<()> { Ok(()) }
        fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> windows::core::Result<()> { Ok(()) }
        fn PostRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> windows::core::Result<()> { Ok(()) }
        fn PreMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> windows::core::Result<()> { Ok(()) }
        fn PostMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> windows::core::Result<()> { Ok(()) }
        fn PreCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> windows::core::Result<()> { Ok(()) }
        fn PostCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> windows::core::Result<()> { Ok(()) }
        fn PostDeleteItem(&self, _: u32, _: Ref<IShellItem>, _: HRESULT, _: Ref<IShellItem>) -> windows::core::Result<()> { Ok(()) }
        fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> windows::core::Result<()> { Ok(()) }
        fn PostNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: &PCWSTR, _: u32, _: HRESULT, _: Ref<IShellItem>) -> windows::core::Result<()> { Ok(()) }
        fn UpdateProgress(&self, _: u32, _: u32) -> windows::core::Result<()> { Ok(()) }
        fn ResetTimer(&self) -> windows::core::Result<()> { Ok(()) }
        fn PauseTimer(&self) -> windows::core::Result<()> { Ok(()) }
        fn ResumeTimer(&self) -> windows::core::Result<()> { Ok(()) }
    }

    /// Raiz do disco do caminho (`C:\`), para perguntar o tipo da unidade.
    fn raiz(caminho: &Path) -> Option<HSTRING> {
        match caminho.components().next()? {
            std::path::Component::Prefix(p) => Some(HSTRING::from(format!("{}\\", p.as_os_str().to_string_lossy()))),
            _ => None,
        }
    }

    pub fn tem_lixeira(caminho: &Path) -> bool {
        // SAFETY: string terminada em zero válida durante a chamada.
        raiz(caminho).is_some_and(|r| unsafe { GetDriveTypeW(&r) } == DRIVE_FIXED)
    }

    pub fn pastas_conhecidas() -> Vec<Local> {
        let pastas = [
            ("areaDeTrabalho", FOLDERID_Desktop),
            ("documentos", FOLDERID_Documents),
            ("downloads", FOLDERID_Downloads),
            ("imagens", FOLDERID_Pictures),
            ("videos", FOLDERID_Videos),
            ("musicas", FOLDERID_Music),
        ];
        pastas
            .into_iter()
            .filter_map(|(tipo, id)| {
                // SAFETY: o Windows aloca a string; liberamos com CoTaskMemFree depois de copiar.
                let caminho = unsafe {
                    let p = SHGetKnownFolderPath(&id, KNOWN_FOLDER_FLAG(0), None).ok()?;
                    let texto = p.to_string().ok();
                    CoTaskMemFree(Some(p.0 as *const _));
                    texto?
                };
                Path::new(&caminho).is_dir().then(|| Local {
                    tipo: tipo.into(),
                    nome: String::new(),
                    caminho,
                    livre: None,
                    total: None,
                })
            })
            .collect()
    }

    pub fn discos() -> Vec<Local> {
        // SAFETY: sem argumentos.
        let mascara = unsafe { GetLogicalDrives() };
        (0..26u8)
            .filter(|i| mascara & (1 << i) != 0)
            .filter_map(|i| {
                let caminho = format!("{}:\\", (b'A' + i) as char);
                let raiz = HSTRING::from(caminho.as_str());
                // SAFETY: strings e buffers válidos durante as chamadas.
                unsafe {
                    let tipo = GetDriveTypeW(&raiz);
                    if ![DRIVE_FIXED, DRIVE_REMOVABLE, DRIVE_CDROM].contains(&tipo) {
                        // Rede e desconhecidos ficam de fora (podem travar a listagem).
                        return None;
                    }
                    let (mut livre, mut total) = (0u64, 0u64);
                    // Leitor de DVD vazio falha aqui: fica de fora.
                    GetDiskFreeSpaceExW(&raiz, Some(&mut livre), Some(&mut total), None).ok()?;
                    let mut rotulo = [0u16; 261];
                    let _ = GetVolumeInformationW(&raiz, Some(&mut rotulo), None, None, None, None);
                    Some(Local {
                        tipo: "disco".into(),
                        nome: crate::sistema::de_utf16(&rotulo),
                        caminho,
                        livre: Some(livre),
                        total: Some(total),
                    })
                }
            })
            .collect()
    }
}

#[cfg(not(windows))]
mod so {
    use std::path::{Path, PathBuf};

    pub fn colar(_: &[PathBuf], _: &Path, _: bool) -> Result<(), String> {
        Err("falha-sistema".into())
    }
    pub fn para_lixeira(_: &[PathBuf]) -> Result<(), String> {
        Err("sem-lixeira".into())
    }
    pub fn tem_lixeira(_: &Path) -> bool {
        false
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("yurin-teste-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn nomes() {
        assert_eq!(nome_valido("  Fotos 2024 "), Some("Fotos 2024"));
        assert_eq!(nome_valido("save.dat"), Some("save.dat"));
        for ruim in ["", " ", ".", "..", "a/b", "a\\b", "x:y", "que?", "fim.", "CON", "nul.txt", "com1"] {
            assert_eq!(nome_valido(ruim), None, "{ruim:?} deveria ser recusado");
        }
    }

    #[test]
    fn caminhos() {
        assert!(caminho_absoluto("relativo\\pasta").is_err());
        assert!(caminho_absoluto(r"C:\a\..\b").is_err());
        assert!(dentro_de(Path::new(r"C:\Jogos\Novo"), Path::new(r"c:\jogos")));
        assert!(dentro_de(Path::new(r"C:\Jogos"), Path::new(r"C:\Jogos\")));
        assert!(!dentro_de(Path::new(r"C:\Jogos2"), Path::new(r"C:\Jogos")));
    }

    #[test]
    fn listar_ordena_e_nomes_livres() {
        let base = pasta_temporaria("listar");
        std::fs::write(base.join("b.txt"), b"12345").unwrap();
        std::fs::write(base.join("A.txt"), b"").unwrap();
        std::fs::create_dir(base.join("zeta")).unwrap();
        let itens = ler_pasta(&base, true).unwrap();
        let nomes: Vec<&str> = itens.iter().map(|i| i.nome.as_str()).collect();
        assert_eq!(nomes, ["zeta", "A.txt", "b.txt"]);
        assert_eq!(itens[2].tamanho, 5);
        assert!(itens[0].pasta);
        assert_eq!(nome_livre(&base, "zeta"), base.join("zeta (2)"));
        assert_eq!(nome_livre(&base, "novo"), base.join("novo"));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn extrai_zip_em_pasta_nova() {
        let base = pasta_temporaria("zip");
        let arquivo = base.join("Jogo.zip");
        {
            let mut zip = zip::ZipWriter::new(std::fs::File::create(&arquivo).unwrap());
            let opcoes = zip::write::SimpleFileOptions::default();
            zip.start_file("roms/fase1.bin", opcoes).unwrap();
            zip.write_all(b"conteudo").unwrap();
            zip.finish().unwrap();
        }
        let destino = extrair_arquivo(&arquivo).unwrap();
        assert_eq!(destino, base.join("Jogo"));
        assert_eq!(std::fs::read(destino.join("roms").join("fase1.bin")).unwrap(), b"conteudo");
        // Segunda extração não mistura com a primeira.
        assert_eq!(extrair_arquivo(&arquivo).unwrap(), base.join("Jogo (2)"));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn recusa_compactado_estranho() {
        let base = pasta_temporaria("estranho");
        let falso = base.join("falso.zip");
        std::fs::write(&falso, b"nao sou zip").unwrap();
        assert_eq!(extrair_arquivo(&falso), Err("compactado-invalido".into()));
        assert!(!base.join("falso").exists(), "pasta vazia deveria sair");
        assert_eq!(extrair_arquivo(&base.join("x.rar")), Err("compactado-nao-suportado".into()));
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// Locais deste PC e copiar/mover pelo `IFileOperation` numa pasta temporária (nada vai para a Lixeira).
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn arquivos_do_pc() {
        for local in locais_arquivos() {
            println!("{} {:?} {} livre={:?}", local.tipo, local.nome, local.caminho, local.livre);
        }
        let base = pasta_temporaria("colar");
        let (a, b) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join("x.txt"), b"1").unwrap();
        so::colar(&[a.join("x.txt")], &b, false).unwrap();
        so::colar(&[a.join("x.txt")], &b, false).unwrap();
        let copias = ler_pasta(&b, true).unwrap().len();
        println!("copias em b: {copias}");
        assert_eq!(copias, 2, "a segunda cópia ganha outro nome");
        so::colar(&[a.join("x.txt")], &b, true).unwrap();
        assert!(!a.join("x.txt").exists());
        println!("tem lixeira em {}: {}", base.display(), so::tem_lixeira(&base));
        std::fs::remove_dir_all(&base).unwrap();
    }
}
