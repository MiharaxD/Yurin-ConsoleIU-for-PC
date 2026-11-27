# Arquitetura

Visão das camadas e dos fluxos. Estado atual e pendências em `STATE.md`; rotas de arquivos em `ROUTES.md`.

## Processos e janelas
- **Janela principal** (Tauri, tela cheia): toda a UI React — Início, Biblioteca, Apps, Web, Arquivos, Configurações.
- **Janela do menu rápido** (`menu`, criada escondida no setup; transparente, sem borda, sempre no topo, fora da barra de tarefas; cobre o monitor da `main`). Pega o foco enquanto está aberta, para o teclado funcionar, e devolve ao fechar à janela que estava na frente. Aparece sobre Brave, apps e jogos em janela/sem borda.
- **Janela do teclado virtual** (`teclado`, criada escondida no setup; transparente, sem borda, sempre no topo, fora da barra de tarefas, sem foco; fica na parte de baixo do monitor da `main`). Não pega o foco: o app da frente recebe as teclas, e a entrada vai por SendInput. Se o Windows a puser na frente, o foco volta ao app anterior.
- **Núcleo Rust** (no mesmo processo Tauri): roda o tempo todo, inclusive com jogo em primeiro plano.

## Fluxo do controle
SDL3 lê o controle no Rust → um **modo de entrada** decide o destino:
- **Interface:** eventos de navegação vão para a `main` (`controle`) ou, com o menu rápido aberto, para a `menu` (`controle-menu`). O Guia abre e fecha o menu rápido; segurá-lo abre o seletor de janelas (mesma janela `menu`).
- **Mouse** (app externo com perfil `mouse`; apps do Yurin por padrão, os outros pelo menu rápido): o controle vira mouse e teclado via SendInput.
- **Nenhum** (app externo sem perfil de mouse): o app lê o controle sozinho.
- **Jogo:** nada é traduzido; só o botão guia (ou combo) abre o menu rápido ou o seletor de janelas.

Os quatro modos estão em `entrada.rs`. O modo vem da janela da frente e do perfil por executável, guardado no banco (`perfis_controle`).

Por cima dos modos: o Select (botão BACK do SDL) abre e fecha o teclado virtual, só nos modos Interface e Mouse. Com o teclado aberto e o menu rápido fechado, o controle vai para ele (`controle-teclado`), exceto o Guia; o mouse virtual fica pausado.

## Biblioteca
Importadores por loja (registro e arquivos locais para instalados + conta para não instalados) e emuladores (pastas de ROMs) alimentam um banco local único. O scraper (SteamGridDB, IGDB, ScreenScraper) completa arte e informações; arte escolhida pelo usuário sempre prevalece. Hoje estão prontos SteamGridDB, ScreenScraper (só para arte das ROMs), IGDB (metadados), os importadores de instalados, as contas de Steam e GOG e os emuladores.

## Mídia e segredos
- Artes: a UI pede (buscar, baixar por URL ou enviar arquivo); o núcleo grava a cópia em `midia\` e o caminho relativo no banco; a UI exibe pelo protocolo de arquivo do Tauri.
- Chaves de API: o núcleo as grava no Gerenciador de Credenciais do Windows; a UI só sabe se estão configuradas.

## Configurações do sistema
- UI chama comandos em `src-tauri/src/sistema/` pelos wrappers de `src/library/api.ts`; o núcleo faz as chamadas Win32/COM.
- Comandos síncronos do Tauri rodam na thread STA do WebView2; APIs de áudio, Wi-Fi, tela e energia rodam numa thread MTA própria (`em_thread_com`).
- Troca de tela com prazo: o núcleo reverte sozinho em 15 s sem `manter_modo`; a UI só mostra a contagem.
- Páginas do Configurações do Windows: lista fechada no núcleo (`ms-settings:`), sem URI vinda da UI. Antes de abrir, o perfil de mouse vai para `ApplicationFrameHost.exe` e `SystemSettings.exe` (app UWP).

## Execução de jogos
Iniciar via protocolo da loja, executável ou emulador com a ROM (hoje) → vigiar processos dentro da pasta do jogo (guarda a partida atual) → registrar tempo e última partida → ao fechar, trazer a janela principal de volta. O menu rápido mostra a partida atual e pode encerrar o jogo pelos processos da pasta (sem injeção).
