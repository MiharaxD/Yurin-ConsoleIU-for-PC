# Rotas por tipo de tarefa

Caminhos confirmados no código. Comandos ficam no `CLAUDE.md`.

## Planejamento
- `DECISIONS.md` (decisões e proibições), `STATE.md` (fase e pendências). Decisão nova ou revertida muda `DECISIONS.md` no mesmo trabalho.

## Interface (React)
- `src/main.tsx`: um bundle para `main`, `menu` e `teclado` (decide pelo rótulo); só `main` chama `atualizarBiblioteca()`; importa a fonte Inter (`@fontsource`) e chama `carregarConfig()` em todas as janelas.
- `src/App.tsx`: abas e pilha de telas (LB/RB trocam aba; B/Esc fecha o painel, a tela do topo ou vai ao Início); ação `menu`; ação `opcoes`; monta `PainelOpcoes` e `sistema` por `secao`.
- `src/navigation/telas.ts`: pilha (`abrirTela`, `substituirTela`, `voltarTela`, `limparTelas`, `focarInicial`); `interceptarVoltar`/`consumirVoltar`/`useTemInterceptador` (painel aberto fecha com B antes de sair da tela); `tabs.tsx`.
- `src/navigation/opcoes.ts`: opções do item focado (`useOpcoesDoItem`, `focarItemComOpcoes`, `abrirOpcoes`, `abrirOpcoesDe`, `useTemOpcoes`). `src/components/PainelOpcoes.tsx`: painel lateral direito.
- `src/components/`: `FocusCard`, `GameCard`, `GameTile` (ladrilho da fileira do Início), `HubDoJogo` (Jogar, "…" e cartões abaixo da fileira), `opcoesDoJogo.tsx` (`acaoPrincipal`, `opcoesDoJogo`), `EmuladorCard`, `Backdrop`, `Slider`, `TextField` (`focusKey`), `LinhaArquivo`, `ButtonHints` (rodapé com ações válidas, glifo do controle e tecla).
- `src/menu/QuickMenu.tsx` (`src/styles/menu.css`): menu rápido em camadas (hora, cartões, barra de ícones) nas telas `menu` e `janelas`. `src/menu/SeletorJanelas.tsx`: lista do seletor.
- `src/teclado/Teclado.tsx` (`src/styles/teclado.css`): teclado virtual; ouve `controle-teclado` e `teclado-aberto`. `teclado/layout.ts`: grade ABNT2 e acentos.
- `src/pages/`: uma tela por arquivo: `Home` (fileira principal de ladrilhos, Favoritos, Emuladores, Apps e Atalhos), `Library`, `Apps`, `GamePage` (usa `library/ficha.ts`), `ArtPage`, `ManualGamePage` (jogo ou app), `Emuladores`, `PerfilEmulador`, `EmuladorPage`, `PlataformaPage` (grade de ROMs), `Settings`, `Web`, `Arquivos`; `pages/sistema/`: `SistemaAudio`, `SistemaRede`, `SistemaTela`, `SistemaEnergia`.
- `src/pages/Arquivos.tsx`: Locais (sem caminho) ou pasta; `PainelArquivo` (opções, foco preso). `src/arquivos/`: `area.ts` (área de transferência interna), `caminhos.ts` (`casaExtensoes` = regra do núcleo).
- Cuidados:
  - Focáveis usam `useFocusable`; o foco visível é `.focused`; ao receber foco, `scrollIntoView`.
  - Item com opções registra no foco (prop `opcoes` em `FocusCard`/`GameTile`, ou `useOpcoesDoItem`).
  - Tela que pode ficar sob outra chama `focarInicial(padrao)`; o foco nunca cai em campo de texto.
  - Arquivos: ao subir de pasta, o foco volta à origem (`substituirTela({ tipo: "pasta", foco })`). `setFocus` não é síncrono.
  - Início: a fileira principal guarda a posição ao voltar; o foco fica à esquerda ao rolar.
  - No navegador: `?menu`, `?menu&janelas`, `?teclado`; `?exemplo` (só `npm run dev`) traz sessão de exemplo com artes SVG.

## Estilo
- `src/styles/tokens.css`: cores, tipos (`--fs-*` × `--text-scale`, `--fw-*`), espaço, foco (`--focus-*`, branco), vidro (`--panel-*`, `--glass-*`), raios, durações. Perfis de acessibilidade em `:root[data-texto]`, `[data-negrito]`, `[data-movimento]`, `[data-contraste]`.
- `src/styles/app.css` (layout, fileiras, cards, abas, `.backdrop` com dissolve); `screens.css` (telas, formulários, `.slider`, `.confirmacao`).
- Referência visual: `docs/referencias/ps5-ui-ux.md` (seção 8 = tradução para o Yurin).
- Cuidados: tokens e rem; margem segura (`--safe-x`, `--safe-y`); foco sempre branco; `--accent` (vinda de `src/library/fundo.ts`) só no fundo, nunca no foco; `.confirmacao` é fixo e flutuante.

## Textos (i18n)
- `src/i18n/pt-BR.json` (chaves por seção, incluindo `menuRapido` e `teclado`); `src/i18n/index.ts`; `src/i18n/erros.ts` (`textoDoErro`, reexportado por `store.ts`). Seções de Configurações em `src/settings/` (ScreenScraper, IGDB, Contas, Acessibilidade, Barra do menu rápido), montadas em `src/pages/Settings.tsx`.
- Cuidados: nada de texto fixo em TSX; `t("chave")`. Código de erro do núcleo vai para `erros.<codigo>`.

## Biblioteca (dados, lojas, artes, sessão)
- `src/library/store.ts`: estado; `atualizarBiblioteca()`, ações (`iniciarJogo`, `instalarJogo`, `alternarFavorito`), helpers (`ehApp`, `ehLocal`, `origem`); recarrega em `biblioteca-mudou`.
- `src/library/api.ts`: wrappers do núcleo (sessão, menu rápido e janelas, perfil, mouse virtual, Brave, sistema, mídia, arquivos), tipos, `urlDaArte()` (aceita `data:`), `isTauri()`.
- `src/library/ficha.ts`: lógica compartilhada da ficha do jogo (tempo, última vez, créditos, informações IGDB), usada por Início, `GamePage` e `HubDoJogo`.
- `fundo.ts`, `formato.ts`, `exemplo.ts` (dados de `?exemplo`).
- `src/settings/config.ts`: configuração em valores de texto (sons, vibração, barra do menu rápido, tamanho do texto, negrito, reduzir movimento, alto contraste); aplica os `data-*` no `<html>`. `src/feedback/sons.ts`: sons sintetizados (`tocar`, `vibrar`, `confirmar`, `recusar`).
- `src-tauri/src/biblioteca/`:
  - `mod.rs`: banco (`abrir`, `migrar`, `gravar`; esquema v6), comandos de jogos, `instalar_jogo`, configuração (`CHAVES_CONFIG`), `LOJAS_LOCAIS`/`SQL_LOCAL`, `aplicar_tempos_steam`, `importar_lojas` (inclui ROMs).
  - `contas.rs`: Steam Web API e GOG (banco do Galaxy); `importar_contas`, `steam_configurado`, `definir_chave_steam`.
  - `emuladores.rs`: `PERFIS`; varredura de ROMs por extensão (até 4 níveis); `comando_da_rom`.
  - `arte.rs`: cópia em `midia\`, cor da capa; `definir_arte_arquivo`, `remover_arte`.
  - `steamgriddb.rs` (API v2, `completar_artes`); `screenscraper.rs` (API v2, ROM por hash até 128 MiB); `buscar_artes` junta as duas (`OpcaoArte.fonte`).
  - `igdb.rs`: API v4; token da Twitch só em memória; `completar_metadados`, `buscar_metadados`, `igdb_configurado`, `definir_credenciais_igdb`.
  - `sessao.rs`: vigia o processo do jogo; `sessao_atual` e `fechar_jogo` (sysinfo, sem injeção); `em_jogo` ignora apps (`SessaoAtual.app`).
  - `steam.rs` (VDF, `tempos()`), `epic.rs`, `gog.rs`, `ea.rs`, `ubisoft.rs`, `battlenet.rs`: importadores de instalados; `registro.rs` (Uninstall); `vdf.rs`.
- Cuidados:
  - Reimportar e contas nunca apagam jogos; conta grava `instalado = 0` com `ON CONFLICT DO NOTHING`.
  - Contas: Steam pela chave e pela conta deste PC; GOG lê cópia temporária do banco do Galaxy (falha = GOG fica de fora).
  - `instalar_jogo`: Steam `steam://install`, GOG `goggalaxy://`, Epic e Ubisoft pelo `iniciar`; o resto erra. `remover_jogo` só remove manual e app; o executável não é tocado.
  - ROMs: id `rom:<emulador>:<caminho relativo>`; ROM sumida fica não instalada; `remover_emulador` tira só do banco.
  - Artes: cópias em `%APPDATA%\app.yurin.console\midia\<jogo>\`; o original nunca muda; trocar ou remover arte, ou o jogo, apaga a cópia (dado interno, fora da Lixeira).
  - `definir_arte_url` só baixa https de `*.steamgriddb.com` ou `*.screenscraper.fr`; `completar_artes` só para instalados, exceto apps.
  - ScreenScraper: `ss_id` = -1 é ROM não reconhecida; erro de rede sem URL (`without_url()`).
  - IGDB: `igdb_id` = -1 não busca sozinho (`buscar_metadados` força); acha pelo id da loja (`external_games`), depois pelo título; apps ficam de fora.

## Entrada e controle
- `src-tauri/src/entrada.rs`: modo pela janela da frente (`modo()`, com cache); `perfil_do_exe` (`perfis_controle`; sem linha: app do Yurin = mouse, resto = nenhum); `acao()`; `MouseVirtual`; helpers de janela (`focar` com fallback de foco, `janela_do_exe`, `tela_cheia`, `permitir_foco`, `trazer_quando_abrir`, `cobrir_monitor`, `digitar_texto`, `tocar_tecla`); módulo `so` (Win32, inclui `janelas_abertas` e `titulo`); comandos `perfil_da_janela`, `definir_mouse_virtual` (menu rápido), `mouse_virtual_do_exe`, `definir_mouse_virtual_do_exe` (`GamePage`), `listar_janelas` (seletor), `garantir_perfil_mouse` (aba Web e páginas do Windows), `fechar_janela_anterior` (WM_CLOSE); testes.
- `src-tauri/src/controle.rs`: SDL3 em thread própria; a cada volta escolhe modo e destino (`enviar()`: `controle`, `controle-menu`, `controle-teclado`); Start → `Botao::Opcoes`; Select → `teclado::alternar_pelo_controle`; Guia: toque → `menu::abrir(Menu)` ou `menu::fechar`; segurar (`SEGURAR_GUIA`, estado em `GUIA_DESDE`, checado no laço) → `menu::abrir(Janelas)`; `vibrar_controle`; testes.
- `src-tauri/src/teclado.rs`: janela `teclado` (`criar`, escondida no setup); `abrir`, `fechar`, `alternar_pelo_controle`; comandos `abrir_teclado` (fecha o menu rápido), `fechar_teclado`, `digitar`, `tecla_especial`; testes.
- `src/input/gamepad.ts`: `controle` no Tauri, Gamepad API no navegador; `pressionar()` vira teclas ou ações (Start = `opcoes`, Guia = `menu`). `actions.ts`: barramento (`back`, `tabPrev`, `tabNext`, `menu`, `opcoes`). `src/input/keyboard.ts`: Esc/Backspace voltar; Q/E abas; F1 = `menu`; F2 e tecla ContextMenu = `opcoes`. `src/input/mouse.ts`: botão lateral voltar; cursor some com o controle; clique direito abre opções (`onContextMenu` nos itens).
- Cuidados:
  - Eventos sintéticos não são `isTrusted`; `keyboard.ts` os ignora.
  - Apertar só chega à UI com a `main` em foco ou com o menu aberto; soltar sempre passa.
  - Ao sair do modo Mouse, `soltar_tudo()` solta os botões apertados.
  - Cache do modo: por janela; recalcula a cada 2 s ou ao mudar um perfil (`GERACAO`).
  - Guia: com o menu aberto, apertar fecha; fechado, toque abre o menu e segurar (500 ms) abre o seletor, nunca os dois. SDL3 que não inicia só loga; o app segue sem controle.

## Núcleo Rust
- `src-tauri/src/lib.rs`: `run()` monta o Tauri (plugins, `Banco`, janelas, `controle::iniciar`, `generate_handler!`; comandos novos entram aí); `trazer_janela()`. `main.rs` só chama `yurin_lib::run()`.
- `src-tauri/src/sistema/`: `mod.rs` (`em_thread_com`, `pagina()` = lista fechada de `ms-settings:`, `abrir_configuracao_windows`, teste ignorado `sistema_do_pc`); `audio.rs` (`estado_audio`, `definir_volume`, `definir_mudo`, `definir_saida` por IPolicyConfig); `wifi.rs` (WLAN API: `estado_wifi`, `buscar_redes`, `conectar_wifi(ssid, senha?)`, `desconectar_wifi`); `tela.rs` (`monitores`, `aplicar_modo`, `manter_modo(token)`, `reverter_modo`, `definir_hdr`; GDI e DisplayConfig); `energia.rs` (`planos_de_energia`, `definir_plano_de_energia`, `energia(acao)`); `midia.rs` (sessão de mídia do Windows, GSMTC: `midia_atual`, `controlar_midia`).
- `src-tauri/src/menu.rs`: janela `menu` (escondida no setup, fora do `tauri.conf.json`); `enum Tela` (`Menu`, `Janelas`); `abrir(app, tela)` (fecha o teclado), `fechar(devolver_foco)`; comandos `abrir_menu_rapido`, `fechar_menu_rapido`, `ir_para_yurin`, `alternar_para_janela(id)` (0 = Yurin).
- `src-tauri/src/arquivos.rs`: aba Arquivos. `listar_pasta(caminho, ocultos)`, `locais_arquivos` (pastas conhecidas e discos; rede fica de fora), `abrir_arquivo`, `criar_pasta`, `renomear` (`nome_valido`), `colar(origens, destino, mover)`, `para_lixeira`, `extrair` (.zip e .7z). `em_thread_sta` roda o `IFileOperation`; testes e teste ignorado `arquivos_do_pc`.
- `src-tauri/src/web.rs`: aba Web. `localizar` (config `brave_caminho` → registro App Paths → `%ProgramFiles%`, `%ProgramFiles(x86)%`, `%LOCALAPPDATA%`); comandos `caminho_brave`, `definir_brave`, `normalizar_endereco`, `abrir_brave`; `endereco_para_url`; teste ignorado `brave_do_pc`. `abrir_brave` põe `--start-fullscreen` salvo `web_tela_cheia` = "0".
- `src-tauri/Cargo.toml`: `reqwest` com native-tls (rustls exigiria cmake); `tokio` com `time` (IGDB); `windows-sys` (foco, entrada e DWM do seletor); `windows` e `windows-core` 0.62 (mesma versão do Tauri; sistema, arquivos e mídia, com feature `Media_Control`); `winreg`; `zip` e `sevenz-rust2`. `capabilities/default.json`: permissões de `main`, `menu` e `teclado`.
- Cuidados:
  - `sistema/`: chamadas COM passam por `em_thread_com`; só `manter_modo` grava a tela no registro; Wi-Fi com serviço WLAN parado (erro 1062) = sem Wi-Fi.
  - `iniciar_jogo` (`biblioteca/mod.rs`): executável (`executar()`, `raw_arg`; depois `permitir_foco` e `trazer_quando_abrir`; `cobrir_monitor` só para apps), ROM pelo emulador, URL `iniciar` pelo `tauri-plugin-opener`.
  - Schema: `VERSAO_ESQUEMA` e `migrar` (`mod.rs`); mudança nova vira bloco `if versao < N`.
  - Credenciais no keyring (`app.yurin.console`; usuários `steamgriddb`, `screenscraper`, `igdb`, `steam`); a UI só sabe se há.
  - `menu.rs`: pega o foco ao abrir e devolve ao fechar (`SetForegroundWindow` no HWND guardado); perder o foco fecha sem devolver. Se o Windows negar o foco mesmo com o fallback de `entrada::focar`, o controle segue, mas o teclado não.
  - `arquivos.rs`: cópia, movimento e Lixeira só em `em_thread_sta` (IFileOperation exige STA). Lixeira só em disco fixo (`DRIVE_FIXED`; senão `sem-lixeira`); item que não cabe na Lixeira é recusado (`nao-cabe-na-lixeira`, sentinela `SoLixeira`). `extrair` recusa `..`, cria pasta nova ao lado (`nome (2)`) e a remove se falhar; senha → `compactado-senha`.
  - `teclado.rs`: a janela não pega o foco (`focusable(false)`); `abrir` devolve o foco se o Windows o tomar.

## Janela e build
- `src-tauri/tauri.conf.json`: janela `main` (tela cheia), `devUrl` 1420, `csp` nulo, `assetProtocol` só `$APPDATA/midia/**`.
- `src-tauri/vendor/sdl3/`: DLL, `.lib` e licença; `build.rs` aponta o linker e copia a DLL; `bundle.resources` leva ao instalador. Atualizar o SDL3: trocar a pasta e a versão do `sdl3-sys` (`Cargo.toml`) juntas; o sufixo `+SDL-x.y.z` tem de ser o da DLL.
- `vite.config.ts`: porta 1420 fixa (`strictPort`); ignora `src-tauri` no watch.

## README
- `README.md` (público, sem detalhes técnicos) com fotos em `docs/imagens/*.jpg`, geradas por `node scripts/capturar-telas.mjs` (Edge headless via CDP, precisa de `npm run dev` na 1420). Atualizar fotos e texto é tarefa do subagent pesquisador, só a pedido do usuário.
