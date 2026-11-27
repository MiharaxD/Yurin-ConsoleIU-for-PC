use std::{env, fs, path::PathBuf};

fn main() {
    // SDL3 oficial pré-compilado (vendor/sdl3): o linker usa SDL3.lib e o exe precisa da SDL3.dll ao lado.
    let sdl = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("vendor").join("sdl3");
    println!("cargo:rustc-link-search=native={}", sdl.display());
    println!("cargo:rerun-if-changed=vendor/sdl3/SDL3.dll");

    // A DLL vai para target/<perfil> (exe do app) e deps; a pasta do perfil é a primeira acima do OUT_DIR com o nome dele.
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let nome_perfil = env::var("PROFILE").unwrap();
    if let Some(perfil) = out.ancestors().find(|p| p.file_name().is_some_and(|n| n == nome_perfil.as_str())) {
        for pasta in [perfil.to_path_buf(), perfil.join("deps")] {
            let _ = fs::copy(sdl.join("SDL3.dll"), pasta.join("SDL3.dll"));
        }
    }

    tauri_build::build()
}
