# Decisões ativas

Decididas com o usuário. Detalhes de implementação ficam em `ROUTES.md` e no código.

## Produto
- **Programa próprio, do zero**, sem depender do Playnite. Por quê: interface pensada como console desde o início.
- **Roda como app, não substitui o shell:** abre no login, em tela cheia, com "Sair para o Windows". Por quê: um bug não pode deixar o PC sem interface. Proíbe trocar o `explorer.exe`.
- **Pessoal, mas pronto para publicar.** Proíbe caminhos fixos e chaves no código. Exige chaves configuradas na interface e instalador simples.
- **Ordem de entrega:** (1) biblioteca: UI por controle, Steam e Epic instalados, jogos manuais com capa/ícone/banner, scraper de arte; (2) emuladores, outras lojas e jogos das contas; (3) camada de console: mouse e teclado virtual, Brave, configurações, arquivos, menu rápido.

## Stack
- **Tauri + React/TypeScript na UI, Rust no núcleo.** Por quê: UI web animada e acesso direto às APIs do Windows pelo Rust.
- **Entrada de controle via SDL3** (Xbox, PlayStation, Switch Pro, genéricos). Exige: ícones de botão conforme o controle conectado (A/B ou ✕/○).
- **SDL3 pré-compilado oficial (3.4.20), versionado em `src-tauri/vendor/sdl3/`.** Por quê: compilar do código-fonte exige cmake, que não está na máquina.
- **Controle só age na interface com o Yurin em foco ou com o menu rápido aberto; soltar sempre passa.** Exceção: o teclado virtual aberto (ver Camada de console). Por quê: com jogo na frente, o controle não mexe no Yurin; soltar sempre passa para não deixar botão preso.
- **Confirmar fica no botão de baixo** (A no Xbox, ✕ no PlayStation); no Nintendo, no da direita (A), como no console.
- **Navegação espacial** com `@noriginmedia/norigin-spatial-navigation`. O foco visível é a classe `.focused`, não o foco do DOM: clique não pode desenhar anel.
- **Chaves e tokens no Gerenciador de Credenciais do Windows**, cadastradas em Configurações (SteamGridDB, ScreenScraper, Steam, IGDB). Por quê: segredo fora do código e do banco. Vale também para as credenciais de desenvolvedor do ScreenScraper (ver `STATE.md`).

## Lojas e biblioteca
- **Lojas:** Steam, Epic, GOG, EA, Ubisoft, Battle.net. Xbox/Game Pass fica de fora.
- **Biblioteca completa das contas** (não só instalados); não instalado tem ação "Instalar", que abre a loja. Algumas lojas não têm API oficial (risco).
- **Biblioteca da conta só por Steam (Web API com a chave do usuário) e GOG (banco local do Galaxy); sem OAuth com segredo de launcher.** Por quê: segredo de launcher no código viola o invariante; Epic, EA, Ubisoft e Battle.net não têm caminho confiável.
- **Scraper com três fontes:** SteamGridDB (capas, banners, ícones, logos), IGDB (descrição, gênero, data, notas), ScreenScraper (ROMs por hash). O usuário escolhe entre as artes achadas ou usa imagem própria.
- **Emuladores:** perfis prontos no núcleo Rust (RetroArch, Dolphin, PCSX2, DuckStation, PPSSPP, RPCS3, Cemu etc.) e personalizado com `{rom}`. Um emulador cadastrado = uma plataforma com uma pasta de ROMs. Por quê: nomes próprios não são traduzidos.
- **Remover emulador** tira só do banco (ROMs e artes copiadas); arquivos do usuário ficam.
- **IGDB com credenciais da Twitch (Client ID e Secret do usuário, no keyring); o token de acesso fica só em memória.** Por quê: segredo fora do código e do banco, sem login do usuário.
- **Tempo de jogo e conquistas:** vigiar processos na pasta do jogo (tempo, última partida, detectar fechamento), importar tempo da Steam, conquistas da Steam e de onde houver API.
- **Tempo da Steam não soma ao medido pelo Yurin:** vale o maior dos dois (tempo e última partida). Por quê: a Steam também conta as partidas abertas pelo Yurin.
- **Apps só adicionados à mão** (não ler o Menu Iniciar), na tabela `jogos` com loja `app`; ficam fora da Biblioteca e da busca do SteamGridDB (só jogos). Cada app pode ter capa e perfil de controle. Por quê: reaproveita arte, edição e remoção já prontas.
- **Dados locais em SQLite:** `biblioteca.db` em `%APPDATA%\app.yurin.console\`, com a pasta `midia\` ao lado. Por quê: o esquema evolui por migrações sem perder dados do usuário.
- **Instalados lidos sem login:** importadores só leem registro do Windows e arquivos locais; GOG e EA abrem pelo executável do jogo, sem o cliente da loja. Por quê: o arquivo do jogo já traz o executável, e o catálogo do EA app é criptografado.
- **Reimportar (lojas ou contas) nunca apaga jogos:** os que sumiram da loja ficam com `instalado = 0`, e favorito e última partida são preservados. Por quê: desinstalar não tira o jogo da biblioteca nem o histórico.

## Camada de console
- **Em jogo** (jogo da biblioteca; apps não contam): mouse virtual desligado; o botão guia (ou combo configurável, ex. Select+Start) abre e fecha o menu rápido em qualquer situação; segurar o guia abre o seletor de janelas.
- **Menu rápido = janela `menu` sempre no topo, sem injeção no jogo.** Pega o foco enquanto está aberto (o teclado precisa dele) e devolve ao fechar. Por quê: injeção pode disparar anti-cheat. Em tela cheia exclusiva, o menu pode não aparecer (ver `STATE.md`).
- **Perfil de controle por executável** (mouse ou nenhum), guardado no banco. Padrão: apps adicionados ao Yurin = mouse; o resto = nenhum; ligado e desligado no menu rápido ou na página do app (só apps; jogos abertos pelo Yurin já ficam no modo Jogo, e apps abertos pelo Yurin seguem o perfil). Brave aberto pela aba Web ganha mouse na primeira vez, sem sobrescrever a escolha feita no menu rápido. Por quê: vale para qualquer app, e um jogo aberto fora do Yurin não recebe cliques fantasmas; a aba Web existe para navegar pelo controle.
- **Aba Web usa o Brave instalado** (processo externo, sem navegador embutido), em tela cheia por padrão. Texto que não é endereço vira busca no Brave; nunca vira opção de linha de comando. Por quê: o navegador do usuário já existe; a busca evita que um texto digitado seja lido como parâmetro.
- **Mouse virtual por SendInput** (entrada simulada do sistema, não injeção): analógico esquerdo = cursor, direito = rolagem; A clica, X clique direito, B volta, Y barra de endereço (Ctrl+L), LB/RB abas do navegador, Start Enter, direcional = setas. Por quê: não toca processos de jogos.
- **Configurações com tela própria:** Áudio, Rede (Wi-Fi), Tela (resolução, Hz, HDR, monitor) e Energia. Bluetooth, outras opções de rede e o resto abrem a página certa do Configurações do Windows, com o mouse virtual ligado nele.
- **Wi-Fi: só WPA/WPA2/WPA3 pessoal e rede aberta**; 802.1X e WEP ficam no Windows. Por quê: perfis corporativos pedem certificados e WEP é inseguro.
- **Foco:** o Windows nega `SetForegroundWindow` quando a última entrada não veio do Yurin (o controle lido pelo SDL não conta). Fallback: Alt simulado e `AttachThreadInput`. Por quê: sem ele, Brave e apps abrem atrás do Yurin.
- **Apps abertos pelo Yurin ganham tela cheia sem borda** (cobrem o monitor); **jogos só vêm para a frente**, pois o próprio jogo escolhe a tela. Por quê: o app não tem tela cheia própria; o jogo já gerencia a sua.
- **Seletor de janelas** = segurar o Guia (500 ms) lista as janelas que o Alt+Tab mostraria, com o Yurin como uma entrada só; o menu rápido tem "Trocar de janela" para teclado e mouse. Por quê: trocar de app sem teclado, sem Alt+Tab.
- **"Fechar esta janela" (menu rápido) envia WM_CLOSE, como o X da janela:** o app pode perguntar antes de salvar. Diferente de "Fechar jogo", que encerra à força. Por quê: fechar páginas do Configurações do Windows sem mouse.
- **Tela: troca provisória com volta automática em 15 s**; só "manter" grava no registro. Por quê: evita ficar com um modo que a tela não suporta.
- **Energia (suspender, reiniciar, desligar) sempre pede confirmação.**
- **Troca de saída de áudio por `IPolicyConfig`** (interface não documentada, como faz o SoundSwitch). Por quê: não há API pública para trocar o padrão. Risco em `STATE.md`.
- **Arquivos:** navegar, abrir, copiar, mover, renomear, criar pasta, mandar para a Lixeira (nunca apagar definitivo), extrair .zip/.7z, "Adicionar como jogo/ROM". Copiar, mover e Lixeira pelo `IFileOperation` (motor do Explorer). Lixeira só em disco fixo, e item que não caberia nela é recusado: nunca há exclusão definitiva. Copiar/recortar usa área própria do Yurin, não a do Windows: a colagem sabe a origem e se é mover.
- **Teclado virtual** = janela `teclado`, sempre no topo, que aparece sobre qualquer app sem pegar o foco (diferente do menu rápido) e digita por SendInput na janela da frente. Grade ABNT2 com acentos ao segurar A. A digita, X apaga, Y espaço, Start Enter, LT segura Shift, LB/RB movem o cursor, B ou Select fecha. Select abre só nos modos Interface e Mouse (num jogo ou app que lê o controle, o Select é dele); com o teclado aberto, ele fica com o controle, exceto o Guia; abrir o menu rápido fecha o teclado. Por quê: o app digitado mantém o foco e nada é injetado em processos.

## Interface
- **Estilo cinemático pela arte:** `.backdrop` com dissolve e véu, painéis de vidro fosco com desfoque. Proíbe: estilo 3D hiper-realista ou neon fixo (rejeitados). Exige: contraste ≥ 4,5:1 sobre qualquer arte e foco sempre visível.
- **Foco sempre branco; a cor da capa só no fundo.** Por quê: contorno branco lê sobre qualquer arte, e cor de marca fica para fora do foco (dossiê, seção 8).
- **Navegação:** abas no topo (Início, Biblioteca, Apps, Web, Arquivos, Configurações) trocadas por LB/RB de qualquer tela; B sempre volta um nível.
- **Início:** fileira de ladrilhos (jogados por último, depois instalados) + Favoritos, Emuladores, Apps e Atalhos. Ao focar um jogo, o hub abaixo traz Jogar, "…" e cartões; o cartão "Editar jogo" (só em jogos e apps adicionados à mão) abre a edição, não um manual em PDF. Por quê: card focado maior e hub vertical, como no console (dossiê, seção 8).
- **Start = Opções do item focado; Guia continua no menu rápido.** Por quê: é o botão Options do console, como o clique direito no PC; o Guia já é do menu rápido.
- **Feedback:** sons sintetizados no app, com timbre distinto para mover, confirmar, voltar e erro; vibração opcional por som; cada um desligável. Por quê: sem arquivos de terceiros e sem copiar os sons da Sony (dossiê).
- **Acessibilidade:** tamanho do texto, negrito, reduzir movimento e alto contraste como tokens globais, ajustados em Configurações. Por quê: acessibilidade de sistema (dossiê, seção 8).
- **Barra do menu rápido personalizável, com o Yurin sempre visível.** Por quê: o Yurin é a saída para o app; ocultá-lo deixaria o usuário preso em outra janela.
- **Idioma:** PT-BR, com todos os textos em arquivos de tradução desde o início. Proíbe: texto de interface fixo no código.
- **Totalmente usável por controle, teclado e mouse**, não só pelo controle. Por quê: decisão do usuário na fase 1. Exige: foco visível e clique em todo item.
- **Escala de 10 pés:** tamanhos, margens e foco seguem diretrizes de TV (valores em `src/styles/tokens.css`). Por quê: interface vista a distância de TV.
