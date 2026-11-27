# Rotas por tipo de tarefa

Caminhos confirmados no código. Comandos ficam no `CLAUDE.md`.

## Planejamento, escopo e prioridades
- **Ir direto para:** `DECISIONS.md` (decisões e proibições), `STATE.md` (fase e pendências).
- **Cuidados:** decisão nova ou revertida muda DECISIONS.md no mesmo trabalho.

## Interface e navegação (React)
- **Ir direto para:**
  - `src/main.tsx`: inicialização; um bundle para `main`, `menu` e `teclado` (decide pelo rótulo); só `main` chama `atualizarBiblioteca()`.
  - `src/teclado/Teclado.tsx` (`src/styles/teclado.css`): teclado virtual; ouve `controle-teclado` e `teclado-aberto`. `src/teclado/layout.ts`: grade ABNT2 e acentos.
  - `src/App.tsx`: abas e pilha de telas (LB/RB trocam aba; B/Esc fecha a tela do topo ou vai ao Início; ação `menu`); monta `sistema` por `secao`.
  - `src/menu/QuickMenu.tsx` (`src/styles/menu.css`): menu rápido, sob demanda; inclui interruptor de mouse virtual, Fechar esta janela (app da frente, só com perfil de app externo) e Teclado virtual.
  - `src/navigation/telas.ts`: pilha (`abrirTela(tela, focoAnterior?)`, `substituirTela`, `voltarTela`, `limparTelas`, `focarInicial`); `interceptarVoltar`/`consumirVoltar` (painel aberto fecha com B antes de sair da tela); tipo `Tela` (`sistema`, `pasta`); `tabs.tsx`: abas.
  - `src/components/`: `FocusCard`, `GameCard`, `Backdrop`, `EmuladorCard`, `Slider` (esquerda/direita mudam; mouse arrasta), `TextField` (`focusKey`).
  - `src/pages/`: uma tela por arquivo: `Home`, `Library`, `Apps`, `GamePage`, `ArtPage`, `ManualGamePage` (jogo ou app), `Emuladores`, `PerfilEmulador`, `EmuladorPage`, `PlataformaPage` (grade de ROMs), `Settings`, `Web`, `Arquivos`.
  - `src/pages/sistema/`: `SistemaAudio`, `SistemaRede`, `SistemaTela`, `SistemaEnergia`.
  - `src/pages/Arquivos.tsx`: Locais (sem caminho) ou pasta; `PainelArquivo` (opções do item, foco preso); cabeçalho e lista paginada. `src/components/LinhaArquivo.tsx`: linha focável com botão de opções.
  - `src/arquivos/`: `area.ts` (área de transferência interna do Yurin); `caminhos.ts` (juntar, pasta acima, extensão; `casaExtensoes` = regra do núcleo).
- **Cuidados:**
  - Focáveis usam `useFocusable`; o foco visível é `.focused`. Fileiras em `FocusContext.Provider`. Ao receber foco, o componente faz `scrollIntoView` (rolagem das Configurações).
  - Tela que pode ficar sob outra chama `focarInicial(padrao)`; o foco nunca cai em campo de texto (`Settings` começa num interruptor).
  - Arquivos: ao subir de pasta, o foco volta à pasta de origem (`substituirTela({ tipo: "pasta", foco })`). `setFocus` não é síncrono: não ler o foco logo depois.
  - `?menu` e `?teclado` no navegador mostram essas janelas; `?exemplo` (só `npm run dev`) traz sessão de exemplo.

## Estilo
- **Ir direto para:** `src/styles/tokens.css` (cores, tipos, espaçamento, foco, durações); `app.css` (layout, fileiras, cards, abas, dicas, `.backdrop`); `screens.css` (telas, formulários, `.slider`, `.confirmacao`).
- **Cuidados:** usar tokens e rem; margem segura (`--safe-x`, `--safe-y`); cor de destaque em `--accent` (`src/library/fundo.ts`). `.confirmacao` é flutuante e fixo: não pode empurrar a página.

## Textos (i18n)
- **Ir direto para:** `src/i18n/pt-BR.json` (abas, inicio, biblioteca, jogo, arte, manual, config, emuladores, web, sistema, arquivos, erros, lojas, dicas, menuRapido, teclado); `src/i18n/index.ts`; `src/i18n/erros.ts` (`textoDoErro`, reexportado por `store.ts`). Seções de Configurações em `src/settings/` (ScreenScraper, IGDB, Contas) e Sistema e páginas do Windows, montadas em `src/pages/Settings.tsx`.
- **Cuidados:** nada de texto fixo em TSX; `t("chave")`. Código de erro do núcleo vai para `erros.<codigo>`.

## Biblioteca (dados, lojas, artes e sessão)
- **Ir direto para:**
  - `src/library/store.ts`: estado; `atualizarBiblioteca()` (lojas, contas, `completarMetadados()`), ações de jogo (`iniciarJogo`, `instalarJogo`, `alternarFavorito`) e helpers (`ehApp`, `ehLocal`, `origem`); recarrega em `biblioteca-mudou`.
  - `src/library/api.ts`: wrappers (sessão, menu rápido, perfil, mouse virtual, Brave, sistema e arquivos), tipos, `urlDaArte()`, `isTauri()`. `fundo.ts`, `formato.ts` (bytes, data), `exemplo.ts` (`?exemplo`, inclui dados de sistema, locais e pasta de arquivos).
  - `src/settings/config.ts` (sons e vibração); `src/feedback/sons.ts`.
  - `src-tauri/src/biblioteca/`:
    - `mod.rs`: banco (`abrir`, `migrar`, `gravar`; esquema v6), comandos de jogos, `instalar_jogo`, configuração (`CHAVES_CONFIG`); `LOJAS_LOCAIS`/`SQL_LOCAL` definem o editável; `aplicar_tempos_steam`; `importar_lojas` também varre ROMs.
    - `contas.rs`: Steam Web API e GOG (banco do Galaxy); `importar_contas`, `steam_configurado`, `definir_chave_steam`.
    - `emuladores.rs`: `PERFIS`; varredura de ROMs por extensão (até 4 níveis); `comando_da_rom`; comandos de emulador.
    - `arte.rs`: cópia em `midia\`, cor da capa; `definir_arte_arquivo`, `remover_arte`.
    - `steamgriddb.rs`: API v2; id da loja antes do título; `completar_artes`. `screenscraper.rs`: API v2; ROM por hash (até 128 MiB). `buscar_artes` junta as duas (`OpcaoArte.fonte`).
    - `igdb.rs`: API v4, token da Twitch só em memória; `completar_metadados`, `buscar_metadados`, `igdb_configurado`, `definir_credenciais_igdb`.
    - `sessao.rs`: vigia o processo do jogo; `sessao_atual` e `fechar_jogo` (sysinfo, sem injeção) alimentam o menu rápido. `em_jogo` ignora sessões de app (`SessaoAtual.app`).
    - `steam.rs` (VDF, `tempos()`), `epic.rs`, `gog.rs`, `ea.rs`, `ubisoft.rs`, `battlenet.rs`: importadores de instalados. `registro.rs` (Uninstall); `vdf.rs`.
- **Cuidados:**
  - Reimportar e contas nunca apagam jogos (`DECISIONS.md`); conta grava `instalado = 0` com `ON CONFLICT DO NOTHING`.
  - Contas: Steam pela chave e pela conta deste PC; GOG lê cópia temporária do banco do Galaxy (se falhar, GOG fica de fora).
  - `instalar_jogo`: Steam `steam://install`, GOG `goggalaxy://`, Epic e Ubisoft pelo link de `iniciar`; o resto erra. `remover_jogo` só remove manual e app; o executável não é tocado.
  - ROMs: id `rom:<emulador>:<caminho relativo>`; ROM que some fica não instalada; `remover_emulador` tira só do banco.
  - Artes: cópias em `%APPDATA%\app.yurin.console\midia\<jogo>\`; o original nunca muda; trocar ou remover a arte, ou o jogo, apaga a cópia (dado interno, fora da Lixeira).
  - `definir_arte_url` só baixa https de `*.steamgriddb.com` ou `*.screenscraper.fr`; `completar_artes` só para instalados, exceto apps.
  - ScreenScraper: `ss_id` = -1 é ROM não reconhecida; erros de rede sem URL (`without_url()`).
  - IGDB: `igdb_id` = -1 não busca sozinho de novo (`buscar_metadados` força); acha pelo id da loja (`external_games`), depois pelo título; apps ficam de fora.

## Entrada e controle
- **Ir direto para:**
  - `src-tauri/src/entrada.rs`: modo pela janela da frente (`modo()`, com cache); `perfil_do_exe` (`perfis_controle`; sem linha: app do Yurin = mouse, resto = nenhum); `acao()`; `MouseVirtual`; helpers de janela (`janela_da_frente`, `focar` com fallback de foco, `janela_do_exe`, `tela_cheia`, `permitir_foco`, `trazer_quando_abrir` (espera a janela do exe e a põe na frente), `cobrir_monitor`, `digitar_texto`, `tocar_tecla`); módulo `so` (Win32); comandos `perfil_da_janela`, `definir_mouse_virtual` (menu rápido), `mouse_virtual_do_exe`, `definir_mouse_virtual_do_exe` (página do app, botão em `GamePage`); `garantir_perfil_mouse` (usado pela aba Web e pelas páginas do Windows); `fechar_janela_anterior` (WM_CLOSE na janela de antes do menu); testes.
  - `src-tauri/src/controle.rs`: SDL3 em thread própria; a cada volta escolhe modo e destino (`enviar()`: `controle`, `controle-menu`, `controle-teclado`); Select → `teclado::alternar_pelo_controle`; Guia → `menu::alternar`; `vibrar_controle`; testes.
  - `src-tauri/src/teclado.rs`: janela `teclado` (`criar`, escondida no setup); `abrir`, `fechar`, `alternar_pelo_controle`; comandos `abrir_teclado` (fecha o menu rápido), `fechar_teclado`, `digitar`, `tecla_especial`; testes.
  - `src/input/gamepad.ts`: `controle` no Tauri, Gamepad API no navegador; `pressionar()` vira teclas ou ações; repete direções. `actions.ts`: barramento (`back`, `tabPrev`, `tabNext`, `menu`).
  - `src/input/keyboard.ts`: Esc/Backspace voltar; Q/E abas; F1 = `menu`; em campo de texto só Esc age. `src/input/mouse.ts`: botão lateral voltar; cursor some com o controle. `vibrar()` em `src/feedback/sons.ts`.
- **Cuidados:**
  - Eventos sintéticos não são `isTrusted`; `keyboard.ts` os ignora.
  - Apertar só chega à UI com a `main` em foco ou com o menu aberto; soltar sempre passa.
  - Ao sair do modo Mouse, `soltar_tudo()` solta os botões apertados.
  - Cache do modo: por janela; recalcula a cada 2 s ou ao mudar um perfil (`GERACAO`).
  - Guia alterna o menu rápido em qualquer situação. SDL3 que não inicia só loga; o app segue sem controle.

## Núcleo Rust
- **Ir direto para:**
  - `src-tauri/src/lib.rs`: `run()` monta o Tauri (plugins, `Banco`, janelas, `controle::iniciar`, `generate_handler!`; comandos novos entram aí); `trazer_janela()`. `main.rs` só chama `yurin_lib::run()`.
  - `src-tauri/src/sistema/`: Configurações do sistema. `mod.rs`: `em_thread_com`, `de_utf16`, `pagina()` (lista fechada de `ms-settings:`), `abrir_configuracao_windows(paginaId)`, teste ignorado `sistema_do_pc`. `audio.rs`: `estado_audio`, `definir_volume`, `definir_mudo`, `definir_saida` (IPolicyConfig). `wifi.rs`: `estado_wifi`, `buscar_redes`, `conectar_wifi(ssid, senha?)`, `desconectar_wifi` (WLAN API). `tela.rs`: `monitores`, `aplicar_modo`, `manter_modo(token)`, `reverter_modo`, `definir_hdr` (GDI e DisplayConfig). `energia.rs`: `planos_de_energia`, `definir_plano_de_energia`, `energia(acao)`.
  - `src-tauri/src/menu.rs`: janela `menu` (escondida no setup, fora do `tauri.conf.json`); `abrir` (fecha o teclado), `fechar(devolver_foco)`, `alternar`; comandos `abrir_menu_rapido`, `fechar_menu_rapido`, `ir_para_yurin`.
  - `src-tauri/src/arquivos.rs`: aba Arquivos. `listar_pasta(caminho, ocultos)`, `locais_arquivos` (pastas conhecidas e discos; rede fica de fora), `abrir_arquivo`, `criar_pasta`, `renomear` (`nome_valido`), `colar(origens, destino, mover)`, `para_lixeira`, `extrair` (.zip e .7z). `em_thread_sta` roda o `IFileOperation`; testes e teste ignorado `arquivos_do_pc`.
  - `src-tauri/src/web.rs`: aba Web. `localizar` (config `brave_caminho` → registro App Paths → `%ProgramFiles%`, `%ProgramFiles(x86)%`, `%LOCALAPPDATA%`); comandos `caminho_brave`, `definir_brave`, `normalizar_endereco`, `abrir_brave`; `endereco_para_url`; teste ignorado `brave_do_pc`. `abrir_brave` põe `--start-fullscreen` salvo `web_tela_cheia` = "0", chama `garantir_perfil_mouse`, `permitir_foco` e `entrada::trazer_quando_abrir` (com Brave já aberto, o callback manda F11 se não estiver em tela cheia).
  - `src-tauri/Cargo.toml`: `reqwest` com native-tls (rustls exigiria cmake); `tokio` com `time` (IGDB); `windows-sys` (foco e entrada); `windows` e `windows-core` 0.62 (mesma versão do Tauri; sistema e arquivos); `winreg` (registro); `zip` e `sevenz-rust2` (extração). `capabilities/default.json`: permissões de `main`, `menu` e `teclado`.
- **Cuidados:**
  - `sistema/`: chamadas COM passam por `em_thread_com`; só `manter_modo` grava a tela no registro; Wi-Fi com serviço WLAN parado (erro 1062) = sem Wi-Fi.
  - `iniciar_jogo` (`biblioteca/mod.rs`): executável (`executar()`, `raw_arg`; depois `permitir_foco` e `trazer_quando_abrir`, com `cobrir_monitor` só para apps da loja `app`), ROM pelo emulador, URL `iniciar` (Steam, Ubisoft) pelo `tauri-plugin-opener`.
  - Schema: `VERSAO_ESQUEMA` e `migrar` (`mod.rs`); mudança nova vira bloco `if versao < N`.
  - Credenciais no keyring (`app.yurin.console`; usuários `steamgriddb`, `screenscraper`, `igdb`, `steam`); a UI só sabe se há.
  - `menu.rs`: pega o foco ao abrir e devolve ao fechar (`SetForegroundWindow` no HWND guardado); perder o foco fecha sem devolver. Se o Windows negar o foco mesmo com o fallback de `entrada::focar`, o controle segue, mas o teclado não.
  - `arquivos.rs`: operações de cópia, movimento e Lixeira só em `em_thread_sta` (IFileOperation exige STA). Lixeira só em disco fixo (`DRIVE_FIXED`; senão `sem-lixeira`); o sentinela `SoLixeira` cancela a exclusão de item sem `TSF_DELETE_RECYCLE_IF_POSSIBLE` (`nao-cabe-na-lixeira`). `extrair` recusa `..`, cria pasta nova ao lado (`nome (2)` se existir) e remove essa pasta se falhar e ela estiver vazia; senha → `compactado-senha`.
  - `teclado.rs`: a janela não pega o foco (`focusable(false)`); `abrir` devolve o foco se o Windows o tomar.

## Janela e build
- **Ir direto para:**
  - `src-tauri/tauri.conf.json`: janela `main` (tela cheia), `devUrl` 1420, `csp` nulo, `assetProtocol` só `$APPDATA/midia/**`.
  - `src-tauri/vendor/sdl3/`: DLL, `.lib` e licença; `build.rs` aponta o linker e copia a DLL; `bundle.resources` leva ao instalador.
  - `vite.config.ts`: porta 1420 fixa (`strictPort`); ignora `src-tauri` no watch.
- **Cuidados:**
  - Atualizar o SDL3: trocar `vendor/sdl3/` e a versão do `sdl3-sys` (`Cargo.toml`) juntas; o sufixo `+SDL-x.y.z` tem de ser o da DLL.
