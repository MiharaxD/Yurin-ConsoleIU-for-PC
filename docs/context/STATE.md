# Estado atual

- **Fase:** 1 e 2 concluídas. Fase 3 (camada de console) pronta no código: menu rápido, mouse virtual, teclado virtual, aba Web, Configurações do sistema e Arquivos.
- **Interface (dossiê de UI do PS5, seção 8, aplicada no código):** foco branco; fonte Inter local; fundo com dissolve; Início em ladrilhos com hub do jogo; painel de opções (Start, clique direito, F2); rodapé de dicas por controle; menu rápido em camadas; sons sintetizados com vibração opcional; acessibilidade (tamanho do texto, negrito, reduzir movimento, alto contraste).
- **Biblioteca:** janela `main` em tela cheia; navegação por controle, teclado e mouse; pilha de telas e abas; PT-BR. Banco SQLite com importadores de instalados (Steam, Epic, GOG, EA, Ubisoft, Battle.net); contas Steam e GOG com ação Instalar; tempo de jogo (Steam e medido pelo Yurin); jogos e apps manuais; artes (SteamGridDB ou arquivo); cor de destaque e fundo; favoritos; Início com ladrilhos (jogados por último, depois instalados); sons e vibração; metadados pelo IGDB; "Sair para o Windows".
- **Emuladores:** perfis prontos ou personalizado; ROMs entram na Biblioteca; grade por plataforma; arte por ScreenScraper e SteamGridDB.
- **Controle:** SDL3 no núcleo (evento `controle`, vibração). Confirmado num controle físico: navegação e vibração.
- **Menu rápido:** Guia (toque) ou F1 abrem e fecham sobre qualquer janela. Em camadas: hora e data; cartões do jogo em andamento (Fechar jogo, com confirmação), do app da frente (mouse virtual, Fechar esta janela) e da mídia do Windows (anterior, tocar/pausar, próxima); barra de ícones (voltar, Yurin, janelas, teclado, mudo), com ordem e ocultos configuráveis (Yurin sempre visível). Segurar o Guia abre o seletor de janelas (lista como o Alt+Tab, pelo controle).
- **Aba Web:** abre o Brave instalado em tela cheia, com endereço ou busca, e sites salvos. Brave pode ser escolhido à mão.
- **Mouse virtual:** perfil por executável (`perfis_controle`), trocado no menu rápido ou na página do app; analógico esquerdo move, direito rola, por SendInput.
- **Teclado virtual:** janela `teclado`; abre pelo Select (modos Interface e Mouse) ou pelo menu rápido; digita na janela da frente sem roubar o foco.
- **Configurações do sistema:** Áudio (volume, mudo, saída padrão); Rede (Wi-Fi: listar, conectar WPA/WPA2/WPA3 pessoal ou aberta, desconectar; Bluetooth e outras opções abrem no Windows); Tela (resolução, Hz, HDR, monitor; troca provisória com confirmação de 15 s); Energia (planos; suspender, reiniciar, desligar com confirmação). Seção Sistema em Configurações também abre páginas do Configurações do Windows. Só leituras testadas no PC de desenvolvimento (desktop sem Wi-Fi).
- **Arquivos:** Locais (pastas do usuário, discos, pastas de ROMs dos emuladores); navegar, abrir, copiar, recortar, colar, renomear, criar pasta, Lixeira com confirmação, extrair .zip/.7z, "Adicionar como ROM" e "Adicionar como jogo/app"; ocultos por config. Testado no app real (Lixeira incluída); cópia e movimento também conferidos numa pasta temporária.
- **Não confirmado:**
  - Interface nova: Start/Opções pelo SDL3 (o núcleo mapeia, não visto no controle); glifos por controle com o SDL3 real; mídia pelo GSMTC real; vibração dos sons; Inter e desfoque no WebView2; menu rápido na janela real (transparência, foco); mudo pela barra; a janela do teclado só lê a acessibilidade ao abrir.
  - Aba Web: mouse virtual nele; janela sem roubar o foco no WebView2.
  - Teclado virtual: transparência da janela; controle físico nele.
  - Menu rápido: transparência da janela `menu` no WebView2 (não vista aberta); sobre jogo real (Guia, foco, fechar jogo); `SetForegroundWindow` devolvendo o foco ao jogo.
  - Mouse virtual: controle físico com app real (movimento, cliques, atalhos, rolagem); aceleração do ponteiro; SendInput em janelas elevadas (UIPI); jogos com anticheat que recusam entrada simulada.
  - Configurações do sistema: ações que alteram o sistema (troca de saída, volume, modo de tela, HDR, Wi-Fi, plano, desligar); Wi-Fi (PC sem Wi-Fi); abrir páginas do Windows pelo controle.
  - Biblioteca: importadores da Epic, GOG, EA, Ubisoft e Battle.net com dados reais (nenhum instalado aqui); `uplay://launch/<id>/0`; filtro do EA por `__Installer`; lista de produtos da Battle.net (só casa uid exato); tipo `FileTask` do GOG; esquema do Galaxy; DLC do GOG na lista da conta (sem filtro); uid da GOG e da Epic contra o IGDB; ids de `external_game_sources` (resolvidos pelo nome); filtro `external_game_source`; `steam://install`; instalar Epic e Ubisoft pelo `iniciar`.
  - Serviços externos sem credencial na máquina: IGDB, ScreenScraper (chamadas, host das mídias, se exigem credenciais na query), SteamGridDB (depende da chave do usuário), Web API da Steam.
  - Emuladores: abrir ROM com emulador real; flags `-f` do RetroArch e do mGBA (prováveis).
  - Arquivos: abrir arquivo pelo app (programa padrão); extrair .7z real; colar com conflito pelo app; recusa de item que não cabe na Lixeira (`nao-cabe-na-lixeira`); "Adicionar como ROM" com emulador real; pastas grandes; discos removíveis.
  - Build: instalador com DLL e licença do SDL3 (`tauri build` não rodado).

## Pendências (prioridade)
1. Fase 3 e interface nova concluídas no código; falta conferir no app real e no controle físico os itens "Não confirmado".

## Em aberto (decidir antes de implementar)
- Hub do jogo: o cartão "manual" abre a edição do jogo manual; confirmar com o usuário se é o esperado.
- Credenciais de desenvolvedor do ScreenScraper para publicar: hoje o usuário as digita; falta distribuir o devid sem pô-lo no código (ex.: injetar no build).
- Nome final do produto (por enquanto "Yurin", o nome da pasta).
- Fonte definitiva (hoje Inter, empacotada), paleta base (hoje em `tokens.css`) e conjunto de ícones (hoje lucide-react).

## Riscos conhecidos
- Contas: Epic sem lista local confirmada (`catcache.bin` não verificado); OAuth exigiria segredo de launcher no código (proibido). EA, Ubisoft e Battle.net sem API oficial para a conta. Galaxy pode mudar o banco sem aviso (falha deixa GOG de fora).
- Steam e Xbox Game Bar capturam o botão guia; o usuário precisa desativá-los para o guia.
- O menu rápido não aparece sobre jogos em tela cheia exclusiva (decisão: sem injeção).
- Teclado virtual não digita em janelas elevadas (UIPI). Com ele aberto, o controle segue para ele mesmo com outra janela na frente (só Select ou B fecham); se um jogo abrir nesse estado, ele fica sem controle até fechar.
- "Fechar jogo" encerra os processos do jogo à força (`kill`); o progresso não salvo no jogo se perde.
- IGDB não tem resumo em português: as descrições ficam em inglês.
- Foco: o fallback (Alt simulado e `AttachThreadInput`) depende de a regra do Windows continuar a mesma; sem ele, Brave e apps abrem atrás do Yurin.
- Troca de saída de áudio usa `IPolicyConfig` (interface não documentada): pode quebrar em atualização do Windows.
