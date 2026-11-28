//! Controle via SDL3 numa thread própria (o Tauri ocupa a thread principal).
//!
//! Converte botões e analógico em botões lógicos e os manda à UI no evento `controle`, só com a
//! janela do Yurin em foco: com um jogo na frente, o controle não mexe no Yurin. O botão Guia abre e
//! fecha o menu rápido (`menu.rs`) em qualquer situação; com ele aberto, tudo vai só para o menu, no
//! evento `controle-menu`. Com um app externo de perfil "mouse virtual" na frente (`entrada.rs`), os
//! botões e analógicos viram mouse e teclado. O Select abre o teclado virtual (`teclado.rs`); aberto,
//! o controle vai só para ele, no evento `controle-teclado`. A vibração chega por canal, porque os ponteiros do SDL
//! só podem ser usados na thread dele.

use std::collections::HashMap;
use std::ffi::CStr;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use sdl3_sys::error::SDL_GetError;
use sdl3_sys::events::*;
use sdl3_sys::gamepad::*;
use sdl3_sys::hints::{SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, SDL_SetHint};
use sdl3_sys::init::{SDL_INIT_GAMEPAD, SDL_Init};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::entrada::{self, Fisico, Modo, MouseVirtual};

const EVENTO_CONTROLE: &str = "controle";
const EVENTO_MENU: &str = "controle-menu";
/// Espera máxima por evento; também é a latência da vibração.
const ESPERA_MS: i32 = 16;
/// Com o mouse virtual ativo, volta mais vezes para o cursor andar liso (~125 Hz).
const ESPERA_MOUSE_MS: i32 = 8;
/// Analógico: inclina além de 50% para mover e volta abaixo de 35% para soltar (evita tremida).
const LIMIAR_APERTAR: i32 = i16::MAX as i32 / 2;
const LIMIAR_SOLTAR: i32 = i16::MAX as i32 * 35 / 100;
/// Segurar o Guia por este tempo abre o seletor de janelas em vez do menu rápido.
const SEGURAR_GUIA: Duration = Duration::from_millis(500);

/// Quando o Guia foi apertado, enquanto ainda não virou toque (menu) nem segurada (seletor).
static GUIA_DESDE: Mutex<Option<Instant>> = Mutex::new(None);

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Botao {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    TabPrev,
    TabNext,
    Menu,
    /// Start/Options/+: opções do item focado na interface (no teclado virtual, Start é Enter).
    Opcoes,
    // Só para o teclado virtual: X apaga, Y espaço, Start confirma, LT segura o Shift.
    Oeste,
    Norte,
    Start,
    GatilhoEsq,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Dispositivo {
    Xbox,
    Playstation,
    Nintendo,
}

#[derive(Serialize, Clone)]
struct EventoControle {
    botao: Botao,
    pressionado: bool,
    dispositivo: Dispositivo,
}

enum Pedido {
    Vibrar { forte: u16, fraco: u16, ms: u32 },
}

/// Estado do Tauri: canal para a thread do controle.
pub struct Controle(Mutex<Option<Sender<Pedido>>>);

fn dispositivo_do_tipo(tipo: SDL_GamepadType) -> Dispositivo {
    match tipo {
        SDL_GamepadType::PS3 | SDL_GamepadType::PS4 | SDL_GamepadType::PS5 => Dispositivo::Playstation,
        t if (SDL_GamepadType::NINTENDO_SWITCH_PRO.0..=SDL_GamepadType::NINTENDO_SWITCH_JOYCON_PAIR.0).contains(&t.0) => {
            Dispositivo::Nintendo
        }
        _ => Dispositivo::Xbox,
    }
}

/// Botão físico → lógico. O SDL nomeia pela posição: no Nintendo, confirmar é o da direita (A),
/// como no console; nos outros, o de baixo (A no Xbox, ✕ no PlayStation).
fn botao_logico(botao: SDL_GamepadButton, dispositivo: Dispositivo) -> Option<Botao> {
    let nintendo = dispositivo == Dispositivo::Nintendo;
    Some(match botao {
        SDL_GamepadButton::SOUTH => if nintendo { Botao::Back } else { Botao::Confirm },
        SDL_GamepadButton::EAST => if nintendo { Botao::Confirm } else { Botao::Back },
        SDL_GamepadButton::LEFT_SHOULDER => Botao::TabPrev,
        SDL_GamepadButton::RIGHT_SHOULDER => Botao::TabNext,
        SDL_GamepadButton::GUIDE => Botao::Menu,
        SDL_GamepadButton::START => Botao::Opcoes,
        SDL_GamepadButton::DPAD_UP => Botao::Up,
        SDL_GamepadButton::DPAD_DOWN => Botao::Down,
        SDL_GamepadButton::DPAD_LEFT => Botao::Left,
        SDL_GamepadButton::DPAD_RIGHT => Botao::Right,
        _ => return None,
    })
}

/// Botão físico → botão do mouse virtual. Confirmar e voltar seguem a convenção de cada console.
fn botao_do_mouse(botao: SDL_GamepadButton, dispositivo: Dispositivo) -> Option<Fisico> {
    Some(match botao {
        SDL_GamepadButton::WEST => Fisico::Oeste,
        SDL_GamepadButton::NORTH => Fisico::Norte,
        SDL_GamepadButton::START => Fisico::Start,
        _ => match botao_logico(botao, dispositivo)? {
            Botao::Confirm => Fisico::Confirmar,
            Botao::Back => Fisico::Voltar,
            Botao::TabPrev => Fisico::Lb,
            Botao::TabNext => Fisico::Rb,
            Botao::Up => Fisico::Cima,
            Botao::Down => Fisico::Baixo,
            Botao::Left => Fisico::Esquerda,
            Botao::Right => Fisico::Direita,
            Botao::Menu | Botao::Opcoes | Botao::Oeste | Botao::Norte | Botao::Start | Botao::GatilhoEsq => return None,
        },
    })
}

/// Botão físico → botão do teclado virtual (o Guia segue para o menu rápido).
fn botao_do_teclado(botao: SDL_GamepadButton, dispositivo: Dispositivo) -> Option<Botao> {
    match botao {
        SDL_GamepadButton::WEST => Some(Botao::Oeste),
        SDL_GamepadButton::NORTH => Some(Botao::Norte),
        SDL_GamepadButton::START => Some(Botao::Start),
        _ => botao_logico(botao, dispositivo).filter(|b| *b != Botao::Menu),
    }
}

/// Gatilho com histerese, como o analógico.
fn gatilho_apertado(valor: i16, atual: bool) -> bool {
    let v = valor as i32;
    if atual { v >= LIMIAR_SOLTAR } else { v >= LIMIAR_APERTAR }
}

/// Direção do analógico esquerdo, com histerese: a direção atual só solta abaixo de `LIMIAR_SOLTAR`.
fn direcao_do_analogico(x: i16, y: i16, atual: Option<Botao>) -> Option<Botao> {
    let (x, y) = (x as i32, y as i32);
    let maior = x.abs().max(y.abs());
    if atual.is_some() && maior >= LIMIAR_SOLTAR && maior < LIMIAR_APERTAR {
        return atual;
    }
    if maior < LIMIAR_APERTAR {
        return None;
    }
    // No SDL, Y negativo é para cima.
    Some(if x.abs() > y.abs() {
        if x > 0 { Botao::Right } else { Botao::Left }
    } else if y > 0 {
        Botao::Down
    } else {
        Botao::Up
    })
}

struct Aberto {
    ptr: *mut SDL_Gamepad,
    dispositivo: Dispositivo,
    x: i16,
    y: i16,
    /// Analógico direito (rolagem no mouse virtual).
    rx: i16,
    ry: i16,
    direcao: Option<Botao>,
    /// Gatilho esquerdo (Shift no teclado virtual).
    lt: bool,
}

fn erro_sdl() -> String {
    // SAFETY: SDL_GetError devolve uma string C válida (talvez vazia) da thread atual.
    unsafe { CStr::from_ptr(SDL_GetError()) }.to_string_lossy().into_owned()
}

/// Inicia a thread do controle e registra o estado `Controle`. Sem SDL, o app segue sem controle.
pub fn iniciar(app: &AppHandle) {
    let (tx, rx) = mpsc::channel();
    app.manage(Controle(Mutex::new(Some(tx))));
    let app = app.clone();
    let _ = thread::Builder::new().name("controle".into()).spawn(move || {
        if let Err(erro) = laco(&app, rx) {
            eprintln!("controle indisponível: {erro}");
            if let Some(estado) = app.try_state::<Controle>() {
                estado.0.lock().map(|mut tx| tx.take()).ok();
            }
        }
    });
}

fn laco(app: &AppHandle, pedidos: Receiver<Pedido>) -> Result<(), String> {
    // SAFETY: chamadas FFI com strings C estáticas; tudo do SDL fica nesta thread.
    unsafe {
        SDL_SetHint(SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, c"1".as_ptr());
        if !SDL_Init(SDL_INIT_GAMEPAD) {
            return Err(erro_sdl());
        }
    }

    let mut abertos: HashMap<u32, Aberto> = HashMap::new();
    // SAFETY: SDL_Event é uma union de dados simples; zero é um valor válido.
    let mut evento: SDL_Event = unsafe { std::mem::zeroed() };

    let mut mouse = MouseVirtual::default();
    let mut ultima_volta = Instant::now();
    let mut usando_mouse = false;

    loop {
        let segurou = GUIA_DESDE
            .lock()
            .map(|mut desde| desde.take_if(|t| t.elapsed() >= SEGURAR_GUIA).is_some())
            .unwrap_or(false);
        if segurou {
            crate::menu::abrir(app, crate::menu::Tela::Janelas);
        }
        // Com o menu rápido aberto, o controle é dele; senão, depende da janela da frente.
        let agora_mouse = !crate::menu::aberto()
            && !crate::teclado::aberto()
            && !abertos.is_empty() && entrada::modo(app) == Modo::Mouse;
        if usando_mouse && !agora_mouse {
            mouse.soltar_tudo();
        }
        usando_mouse = agora_mouse;
        if usando_mouse {
            let (mut esq, mut dir) = ((0i16, 0i16), (0i16, 0i16));
            // Vale o analógico mais inclinado entre os controles conectados.
            for a in abertos.values() {
                if (a.x as i32).abs().max((a.y as i32).abs()) > (esq.0 as i32).abs().max((esq.1 as i32).abs()) {
                    esq = (a.x, a.y);
                }
                if (a.rx as i32).abs().max((a.ry as i32).abs()) > (dir.0 as i32).abs().max((dir.1 as i32).abs()) {
                    dir = (a.rx, a.ry);
                }
            }
            mouse.avancar(ultima_volta.elapsed(), esq, dir);
        }
        ultima_volta = Instant::now();

        let espera = if usando_mouse { ESPERA_MOUSE_MS } else { ESPERA_MS };
        // SAFETY: `evento` é um buffer válido; o SDL foi iniciado nesta thread.
        let chegou = unsafe { SDL_WaitEventTimeout(&mut evento, espera) };
        if chegou {
            let destino = if usando_mouse { Some(&mut mouse) } else { None };
            // SAFETY: o campo lido da union corresponde ao tipo do evento.
            unsafe { tratar(app, &evento, &mut abertos, destino) };
        }
        while let Ok(pedido) = pedidos.try_recv() {
            match pedido {
                Pedido::Vibrar { forte, fraco, ms } => {
                    for aberto in abertos.values() {
                        // SAFETY: ponteiro aberto por SDL_OpenGamepad e ainda não fechado.
                        unsafe { SDL_RumbleGamepad(aberto.ptr, forte, fraco, ms) };
                    }
                }
            }
        }
    }
}

/// `mouse`: com o mouse virtual ativo, os botões (exceto o Guia) vão para ele em vez da UI.
unsafe fn tratar(app: &AppHandle, evento: &SDL_Event, abertos: &mut HashMap<u32, Aberto>, mouse: Option<&mut MouseVirtual>) {
    let tipo = unsafe { evento.r#type };
    if SDL_EVENT_GAMEPAD_ADDED == tipo {
        let id = unsafe { evento.gdevice.which };
        let ptr = unsafe { SDL_OpenGamepad(id) };
        if !ptr.is_null() {
            let dispositivo = dispositivo_do_tipo(unsafe { SDL_GetGamepadType(ptr) });
            abertos.insert(id.0, Aberto { ptr, dispositivo, x: 0, y: 0, rx: 0, ry: 0, direcao: None, lt: false });
        }
    } else if SDL_EVENT_GAMEPAD_REMOVED == tipo {
        let id = unsafe { evento.gdevice.which };
        if let Some(aberto) = abertos.remove(&id.0) {
            if let Some(direcao) = aberto.direcao {
                enviar(app, direcao, false, aberto.dispositivo);
            }
            unsafe { SDL_CloseGamepad(aberto.ptr) };
        }
    } else if SDL_EVENT_GAMEPAD_BUTTON_DOWN == tipo || SDL_EVENT_GAMEPAD_BUTTON_UP == tipo {
        let e = unsafe { evento.gbutton };
        let Some(aberto) = abertos.get(&e.which.0) else { return };
        let fisico = SDL_GamepadButton(e.button as i32);
        if fisico == SDL_GamepadButton::BACK {
            if e.down {
                crate::teclado::alternar_pelo_controle(app);
            }
            return;
        }
        if fisico != SDL_GamepadButton::GUIDE && teclado_recebe() {
            if let Some(botao) = botao_do_teclado(fisico, aberto.dispositivo) {
                enviar(app, botao, e.down, aberto.dispositivo);
            }
            return;
        }
        if let Some(mouse) = mouse {
            if fisico != SDL_GamepadButton::GUIDE {
                if let Some(botao) = botao_do_mouse(fisico, aberto.dispositivo) {
                    mouse.botao(botao, e.down);
                }
                return;
            }
        }
        if let Some(botao) = botao_logico(fisico, aberto.dispositivo) {
            enviar(app, botao, e.down, aberto.dispositivo);
        }
    } else if SDL_EVENT_GAMEPAD_AXIS_MOTION == tipo {
        let e = unsafe { evento.gaxis };
        let Some(aberto) = abertos.get_mut(&e.which.0) else { return };
        match SDL_GamepadAxis(e.axis as i32) {
            SDL_GamepadAxis::LEFTX => aberto.x = e.value,
            SDL_GamepadAxis::LEFTY => aberto.y = e.value,
            SDL_GamepadAxis::RIGHTX => {
                aberto.rx = e.value;
                return;
            }
            SDL_GamepadAxis::RIGHTY => {
                aberto.ry = e.value;
                return;
            }
            SDL_GamepadAxis::LEFT_TRIGGER => {
                let apertado = gatilho_apertado(e.value, aberto.lt);
                if apertado != aberto.lt {
                    aberto.lt = apertado;
                    if teclado_recebe() || !apertado {
                        enviar(app, Botao::GatilhoEsq, apertado, aberto.dispositivo);
                    }
                }
                return;
            }
            _ => return,
        }
        let nova = direcao_do_analogico(aberto.x, aberto.y, aberto.direcao);
        if nova != aberto.direcao {
            if let Some(antiga) = aberto.direcao {
                enviar(app, antiga, false, aberto.dispositivo);
            }
            if let Some(nova) = nova {
                enviar(app, nova, true, aberto.dispositivo);
            }
            aberto.direcao = nova;
        }
    }
}

/// Guia: com o menu aberto, apertar fecha; senão, um toque (soltar antes de `SEGURAR_GUIA`) abre o menu
/// rápido e segurar abre o seletor de janelas (no laço). Com o menu aberto, tudo vai para ele. Senão,
/// soltar sempre passa (a UI não fica com botão preso) e apertar só com o Yurin em foco.
fn enviar(app: &AppHandle, botao: Botao, pressionado: bool, dispositivo: Dispositivo) {
    if botao == Botao::Menu {
        let Ok(mut desde) = GUIA_DESDE.lock() else { return };
        if pressionado {
            if crate::menu::aberto() {
                *desde = None;
                crate::menu::fechar(app, true);
            } else {
                *desde = Some(Instant::now());
            }
        } else if desde.take().is_some() {
            crate::menu::abrir(app, crate::menu::Tela::Menu);
        }
        return;
    }
    let evento = EventoControle { botao, pressionado, dispositivo };
    if crate::menu::aberto() {
        let _ = app.emit_to(crate::menu::ROTULO, EVENTO_MENU, evento);
        return;
    }
    if crate::teclado::aberto() {
        let _ = app.emit_to(crate::teclado::ROTULO, crate::teclado::EVENTO_CONTROLE, evento);
        return;
    }
    // Botões exclusivos do teclado virtual não vão para a UI principal.
    if matches!(botao, Botao::Oeste | Botao::Norte | Botao::Start | Botao::GatilhoEsq) {
        return;
    }
    if pressionado {
        let em_foco = app
            .get_webview_window("main")
            .and_then(|janela| janela.is_focused().ok())
            .unwrap_or(false);
        if !em_foco {
            return;
        }
    }
    let _ = app.emit_to("main", EVENTO_CONTROLE, evento);
}

fn teclado_recebe() -> bool {
    crate::teclado::aberto() && !crate::menu::aberto()
}

/// Vibra os controles conectados. Intensidades de 0 a 1.
#[tauri::command]
pub fn vibrar_controle(estado: tauri::State<'_, Controle>, forte: f64, fraco: f64, ms: u32) {
    let escala = |v: f64| (v.clamp(0.0, 1.0) * u16::MAX as f64) as u16;
    if let Ok(tx) = estado.0.lock() {
        if let Some(tx) = tx.as_ref() {
            let _ = tx.send(Pedido::Vibrar { forte: escala(forte), fraco: escala(fraco), ms: ms.min(2000) });
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn confirmar_segue_a_convencao_de_cada_console() {
        assert_eq!(botao_logico(SDL_GamepadButton::SOUTH, Dispositivo::Xbox), Some(Botao::Confirm));
        assert_eq!(botao_logico(SDL_GamepadButton::SOUTH, Dispositivo::Playstation), Some(Botao::Confirm));
        assert_eq!(botao_logico(SDL_GamepadButton::EAST, Dispositivo::Nintendo), Some(Botao::Confirm));
        assert_eq!(botao_logico(SDL_GamepadButton::SOUTH, Dispositivo::Nintendo), Some(Botao::Back));
        assert_eq!(botao_logico(SDL_GamepadButton::START, Dispositivo::Xbox), Some(Botao::Opcoes));
    }

    #[test]
    fn botoes_do_mouse_virtual() {
        assert_eq!(botao_do_mouse(SDL_GamepadButton::SOUTH, Dispositivo::Xbox), Some(Fisico::Confirmar));
        assert_eq!(botao_do_mouse(SDL_GamepadButton::EAST, Dispositivo::Nintendo), Some(Fisico::Confirmar));
        assert_eq!(botao_do_mouse(SDL_GamepadButton::WEST, Dispositivo::Xbox), Some(Fisico::Oeste));
        assert_eq!(botao_do_mouse(SDL_GamepadButton::GUIDE, Dispositivo::Xbox), None);
    }

    #[test]
    fn botoes_do_teclado_virtual() {
        assert_eq!(botao_do_teclado(SDL_GamepadButton::WEST, Dispositivo::Xbox), Some(Botao::Oeste));
        assert_eq!(botao_do_teclado(SDL_GamepadButton::START, Dispositivo::Xbox), Some(Botao::Start));
        assert_eq!(botao_do_teclado(SDL_GamepadButton::SOUTH, Dispositivo::Xbox), Some(Botao::Confirm));
        assert_eq!(botao_do_teclado(SDL_GamepadButton::GUIDE, Dispositivo::Xbox), None);
        assert!(gatilho_apertado(i16::MAX, false));
        assert!(gatilho_apertado(i16::MAX / 5 * 2, true));
        assert!(!gatilho_apertado(i16::MAX / 5 * 2, false));
    }

    #[test]
    fn tipo_do_controle() {
        assert_eq!(dispositivo_do_tipo(SDL_GamepadType::PS5), Dispositivo::Playstation);
        assert_eq!(dispositivo_do_tipo(SDL_GamepadType::NINTENDO_SWITCH_PRO), Dispositivo::Nintendo);
        assert_eq!(dispositivo_do_tipo(SDL_GamepadType::XBOXONE), Dispositivo::Xbox);
        assert_eq!(dispositivo_do_tipo(SDL_GamepadType::UNKNOWN), Dispositivo::Xbox);
    }

    /// Lista os controles que o SDL3 enxerga neste PC: `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn listar_controles_do_pc() {
        unsafe {
            assert!(SDL_Init(SDL_INIT_GAMEPAD), "{}", erro_sdl());
            let mut n = 0;
            let ids = SDL_GetGamepads(&mut n);
            println!("controles: {n}");
            for i in 0..n as usize {
                let id = *ids.add(i);
                let nome = SDL_GetGamepadNameForID(id);
                let nome = if nome.is_null() { "?".into() } else { CStr::from_ptr(nome).to_string_lossy() };
                println!("  {nome}");
            }
            sdl3_sys::stdinc::SDL_free(ids.cast());
        }
    }

    #[test]
    fn analogico_com_histerese() {
        let max = i16::MAX;
        assert_eq!(direcao_do_analogico(0, 0, None), None);
        assert_eq!(direcao_do_analogico(max, 0, None), Some(Botao::Right));
        assert_eq!(direcao_do_analogico(0, -max, None), Some(Botao::Up));
        // Entre os limiares: mantém se já estava apertado, não aperta se não estava.
        let meio = (max as i32 * 40 / 100) as i16;
        assert_eq!(direcao_do_analogico(meio, 0, Some(Botao::Right)), Some(Botao::Right));
        assert_eq!(direcao_do_analogico(meio, 0, None), None);
        assert_eq!(direcao_do_analogico(max / 10, 0, Some(Botao::Right)), None);
    }
}
