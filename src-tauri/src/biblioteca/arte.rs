//! Artes dos jogos: arquivos em `midia\<jogo>\<tipo>-<carimbo>.<ext>` e caminho relativo no banco.
//! A cor de destaque sai da capa no momento em que ela é gravada.

use std::path::Path;

use image::{GenericImageView, ImageFormat};
use rusqlite::params;
use tauri::State;

use super::{erro, Banco};

/// Tipo de arte → coluna do banco. Lista fechada: o nome da coluna entra no SQL.
pub fn coluna(tipo: &str) -> Result<&'static str, String> {
    match tipo {
        "capa" => Ok("capa"),
        "banner" => Ok("banner"),
        "logo" => Ok("logo"),
        "icone" => Ok("icone"),
        _ => Err(format!("tipo de arte desconhecido: {tipo}")),
    }
}

/// Pasta do jogo dentro da mídia (o `:` do id não vale em nome de pasta no Windows).
pub fn pasta_do_jogo(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

/// Cor de destaque: média da capa, com saturação mínima e luminosidade fixa para ler bem sobre o fundo escuro.
fn cor_de_destaque(bytes: &[u8]) -> Option<String> {
    let img = image::load_from_memory(bytes).ok()?.thumbnail(24, 24);
    let (mut r, mut g, mut b, mut n) = (0f32, 0f32, 0f32, 0f32);
    for (_, _, p) in img.pixels() {
        if p[3] < 128 {
            continue;
        }
        r += p[0] as f32;
        g += p[1] as f32;
        b += p[2] as f32;
        n += 1.0;
    }
    if n == 0.0 {
        return None;
    }
    let (h, s, _) = rgb_para_hsl(r / n / 255.0, g / n / 255.0, b / n / 255.0);
    let (r, g, b) = hsl_para_rgb(h, s.max(0.45).min(0.85), 0.66);
    Some(format!("#{:02x}{:02x}{:02x}", (r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8))
}

fn rgb_para_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if max == min {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h / 6.0, s, l)
}

fn hsl_para_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let canal = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (canal(h + 1.0 / 3.0), canal(h), canal(h - 1.0 / 3.0))
}

/// Grava a imagem como arte do jogo, troca a anterior e, se for capa, atualiza a cor de destaque.
pub fn salvar(banco: &Banco, id: &str, tipo: &str, bytes: &[u8]) -> Result<(), String> {
    let col = coluna(tipo)?;
    let ext = match image::guess_format(bytes).map_err(|_| "formato-nao-suportado".to_string())? {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpg",
        ImageFormat::WebP => "webp",
        _ => return Err("formato-nao-suportado".into()),
    };
    let pasta = pasta_do_jogo(id);
    std::fs::create_dir_all(banco.midia.join(&pasta)).map_err(erro)?;
    let carimbo = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(erro)?.as_millis();
    let relativo = format!("{pasta}/{tipo}-{carimbo}.{ext}");
    std::fs::write(banco.midia.join(&relativo), bytes).map_err(erro)?;

    let conn = banco.conn()?;
    let anterior: Option<String> = conn
        .query_row(&format!("SELECT {col} FROM jogos WHERE id = ?1"), params![id], |r| r.get(0))
        .map_err(erro)?;
    conn.execute(&format!("UPDATE jogos SET {col} = ?1 WHERE id = ?2"), params![relativo, id]).map_err(erro)?;
    if tipo == "capa" {
        conn.execute("UPDATE jogos SET cor = ?1 WHERE id = ?2", params![cor_de_destaque(bytes), id]).map_err(erro)?;
    }
    if let Some(anterior) = anterior {
        let _ = std::fs::remove_file(banco.midia.join(anterior));
    }
    Ok(())
}

/// Imagem própria do usuário: o arquivo é copiado para a mídia (o original não é tocado).
#[tauri::command]
pub fn definir_arte_arquivo(banco: State<'_, Banco>, id: String, tipo: String, caminho: String) -> Result<(), String> {
    let bytes = std::fs::read(Path::new(&caminho)).map_err(erro)?;
    salvar(&banco, &id, &tipo, &bytes)
}

#[tauri::command]
pub fn remover_arte(banco: State<'_, Banco>, id: String, tipo: String) -> Result<(), String> {
    let col = coluna(&tipo)?;
    let conn = banco.conn()?;
    let anterior: Option<String> = conn
        .query_row(&format!("SELECT {col} FROM jogos WHERE id = ?1"), params![id], |r| r.get(0))
        .map_err(erro)?;
    conn.execute(&format!("UPDATE jogos SET {col} = NULL WHERE id = ?1"), params![id]).map_err(erro)?;
    if tipo == "capa" {
        conn.execute("UPDATE jogos SET cor = NULL WHERE id = ?1", params![id]).map_err(erro)?;
    }
    if let Some(anterior) = anterior {
        let _ = std::fs::remove_file(banco.midia.join(anterior));
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cor_de_capa_vermelha_e_clara_e_avermelhada() {
        let mut png = Vec::new();
        let img = image::RgbImage::from_pixel(8, 8, image::Rgb([120, 10, 10]));
        img.write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png).unwrap();
        let cor = cor_de_destaque(&png).unwrap();
        let r = u8::from_str_radix(&cor[1..3], 16).unwrap();
        let g = u8::from_str_radix(&cor[3..5], 16).unwrap();
        assert!(r > 200 && g < r, "{cor}");
    }

    #[test]
    fn pasta_sem_caracteres_invalidos() {
        assert_eq!(pasta_do_jogo("steam:108600"), "steam_108600");
    }
}
