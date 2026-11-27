//! Programas instalados, lidos das chaves de desinstalação do Windows (`...\CurrentVersion\Uninstall`, nas
//! visões 64 e 32 bits e no usuário). Base dos importadores de GOG, EA, Ubisoft e Battle.net.

/// Uma chave de desinstalação, só com os valores que os importadores usam.
#[derive(Default, Clone)]
pub struct Programa {
    pub chave: String,
    pub nome: Option<String>,
    pub editora: Option<String>,
    pub pasta: Option<String>,
    pub desinstalar: Option<String>,
}

pub fn programas() -> Vec<Programa> {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        use winreg::RegKey;
        const UNINSTALL: &str = r"Microsoft\Windows\CurrentVersion\Uninstall";
        let fontes = [
            (HKEY_LOCAL_MACHINE, format!(r"SOFTWARE\{UNINSTALL}")),
            (HKEY_LOCAL_MACHINE, format!(r"SOFTWARE\WOW6432Node\{UNINSTALL}")),
            (HKEY_CURRENT_USER, format!(r"Software\{UNINSTALL}")),
        ];
        let mut lista: Vec<Programa> = Vec::new();
        for (raiz, caminho) in fontes {
            let Ok(base) = RegKey::predef(raiz).open_subkey(&caminho) else { continue };
            for chave in base.enum_keys().flatten() {
                if lista.iter().any(|p| p.chave.eq_ignore_ascii_case(&chave)) {
                    continue;
                }
                let Ok(k) = base.open_subkey(&chave) else { continue };
                let valor = |nome: &str| {
                    k.get_value::<String, _>(nome).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
                };
                lista.push(Programa {
                    nome: valor("DisplayName"),
                    editora: valor("Publisher"),
                    pasta: valor("InstallLocation").map(|p| p.trim_matches('"').to_string()),
                    desinstalar: valor("UninstallString"),
                    chave,
                });
            }
        }
        lista
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// Valor de texto de uma chave em `HKEY_LOCAL_MACHINE`.
pub fn valor_maquina(caminho: &str, nome: &str) -> Option<String> {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(caminho).ok()?.get_value::<String, _>(nome).ok()
    }
    #[cfg(not(windows))]
    {
        let _ = (caminho, nome);
        None
    }
}

/// Subchaves de uma chave em `HKEY_LOCAL_MACHINE`, ou `None` se ela não existe.
pub fn subchaves_maquina(caminho: &str) -> Option<Vec<String>> {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        let chave = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(caminho).ok()?;
        Some(chave.enum_keys().flatten().collect())
    }
    #[cfg(not(windows))]
    {
        let _ = caminho;
        None
    }
}
