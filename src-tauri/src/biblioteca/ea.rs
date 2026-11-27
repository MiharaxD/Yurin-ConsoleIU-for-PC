//! Jogos instalados pelo EA app: chaves de desinstalação cuja pasta tem `__Installer\installerdata.xml`.
//! O catálogo do próprio app é criptografado, então o jogo abre direto pelo executável do manifesto (o jogo
//! chama o EA app se precisar).

use std::fs;
use std::path::Path;

use super::registro::Programa;
use super::Encontrado;

/// Texto do primeiro `<tag>...</tag>` em `xml`, sem espaços e com as entidades básicas desfeitas.
fn conteudo(xml: &str, tag: &str) -> Option<String> {
    let abre = format!("<{tag}>");
    let inicio = xml.find(&abre)? + abre.len();
    let fim = xml[inicio..].find(&format!("</{tag}>"))? + inicio;
    let texto = xml[inicio..fim].trim();
    let texto = texto.strip_prefix("<![CDATA[").and_then(|t| t.strip_suffix("]]>")).unwrap_or(texto);
    let texto = texto.replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
    Some(texto.trim().to_string()).filter(|t| !t.is_empty())
}

/// Executável (relativo à pasta), argumentos e id da oferta. Pula os lançadores de teste (`<trial>true`).
fn manifesto(xml: &str) -> Option<(String, Option<String>, Option<String>)> {
    let runtime = xml.find("<runtime>").map_or(xml, |i| &xml[i..]);
    let lancador = runtime
        .split("<launcher")
        .skip(1)
        .map(|bloco| bloco.split("</launcher>").next().unwrap_or(bloco))
        .find(|bloco| conteudo(bloco, "trial").as_deref() != Some("true") && conteudo(bloco, "filePath").is_some())?;
    let caminho = conteudo(lancador, "filePath")?;
    // `[HKEY_LOCAL_MACHINE\SOFTWARE\...\Install Dir]bin\jogo.exe`: o prefixo é a própria pasta do jogo.
    let relativo = caminho.rsplit_once(']').map_or(caminho.as_str(), |(_, r)| r).trim_start_matches(['\\', '/']);
    let argumentos = conteudo(lancador, "parameters");
    let oferta = conteudo(xml, "contentID");
    Some((relativo.replace('/', "\\"), argumentos, oferta))
}

fn ler(p: &Programa) -> Option<Encontrado> {
    let pasta = Path::new(p.pasta.as_deref()?);
    let xml = fs::read_to_string(pasta.join(r"__Installer\installerdata.xml")).ok()?;
    let (relativo, argumentos, oferta) = manifesto(&xml)?;
    let exe = pasta.join(relativo);
    if !exe.is_file() {
        return None;
    }
    Some(Encontrado {
        loja: "ea",
        externo: oferta.unwrap_or_else(|| p.chave.clone()),
        titulo: p.nome.clone().unwrap_or_else(|| p.chave.clone()),
        pasta: Some(pasta.to_string_lossy().into_owned()),
        iniciar: exe.to_string_lossy().into_owned(),
        argumentos,
    })
}

/// Lista os jogos instalados. `None` se não houver nenhum jogo do EA app no PC.
pub fn instalados(programas: &[Programa]) -> Option<Vec<Encontrado>> {
    let mut jogos: Vec<Encontrado> = Vec::new();
    for jogo in programas.iter().filter_map(ler) {
        if !jogos.iter().any(|j| j.externo == jogo.externo) {
            jogos.push(jogo);
        }
    }
    (!jogos.is_empty()).then_some(jogos)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_lancador_do_manifesto() {
        let xml = r#"<DiPManifest version="4.0">
          <contentIDs><contentID>Origin.OFR.50.0002694</contentID></contentIDs>
          <runtime>
            <launcher><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\Respawn\Apex\Install Dir]r5apex_trial.exe</filePath><trial>true</trial></launcher>
            <launcher uid="x"><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\Respawn\Apex\Install Dir]bin\r5apex.exe</filePath>
              <parameters>-a &amp; -b</parameters><trial>false</trial></launcher>
          </runtime></DiPManifest>"#;
        let (exe, args, oferta) = manifesto(xml).unwrap();
        assert_eq!(exe, r"bin\r5apex.exe");
        assert_eq!(args.as_deref(), Some("-a & -b"));
        assert_eq!(oferta.as_deref(), Some("Origin.OFR.50.0002694"));
    }
}
