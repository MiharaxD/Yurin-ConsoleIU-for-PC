# Dossiê: interface e identidade visual do PS5

Estudo de referência da UI/UX do sistema do PlayStation 5 para orientar o Yurin. Não é para copiar: o Yurin não reproduz marca, arte, sons ou layout exatos da Sony. Serve para entender **por que** a interface funciona e adaptar os princípios.

**Legenda de confiança**
- **[F]** fato com fonte (lista no fim).
- **[O]** observação de uso do console, sem documentação oficial.
- **[P]** proposta para o Yurin.

---

## 1. Filosofia declarada

- **Jogo e sistema como um só mundo [F].** Hideaki Nishino (então VP de plataforma) disse que todo console até então tratava "o jogo e a UI como dois mundos separados", e que o PS5 quis juntar os dois. O objetivo era levar o jogador ao jogo "de forma mais fácil e rápida" e respeitar o tempo dele.
- **O sistema conhece o conteúdo do jogo [F].** As Atividades são definidas pelos desenvolvedores (fases, missões, desafios), e o sistema as mostra sem precisar abrir o jogo. Nishino comparou as Atividades ao "cardápio na vitrine de um restaurante".
- **Camadas, não telas [F/O].** O Centro de Controle aparece por cima do jogo, sem tirar o jogador dele. Quase tudo que no PS4 exigia sair do jogo (amigos, troféus, música, dicas) virou um cartão sobre o jogo.
- **Arte do jogo como tema [F].** No lançamento não havia temas: o fundo é sempre a arte do jogo focado. A identidade do sistema é discreta para o jogo ser protagonista.

**Lição para o Yurin [P]:** o Yurin já segue isso (fundo pela arte do jogo, menu rápido por cima de qualquer janela). O próximo passo seria mostrar mais "ações de dentro" do jogo sem abri-lo: tempo de jogo, última sessão, conquistas, artes e manuais.

---

## 2. Identidade visual

### 2.1 Tipografia
- **SST [F]:** fonte corporativa da Sony, desenhada pela Monotype a partir de bases neo-grotescas (Helvetica e Frutiger), com suporte a mais de 90 idiomas. É usada no PS4 e no PS5 e é proprietária.
- **Uso [O]:**
  - Títulos de jogo em peso leve ou regular e tamanho grande. A hierarquia vem do tamanho e do espaço, não do negrito.
  - Rótulos de menu e botões em caixa normal (frase), sem caixa alta gritante.
  - Números (horário, bateria, progresso) em tamanho pequeno, com cinza claro.
  - Pouquíssimos pesos na tela (2, no máximo 3).
- **[P] Alternativa livre:** Inter ou Source Sans 3, com pesos 300/400/600. Evitar condensadas e serifadas.

### 2.2 Cor
- **Base [O]:**
  - Fundo quase preto, nunca preto puro, coberto pela arte do jogo com escurecimento em gradiente: mais escuro embaixo e à esquerda, onde ficam os textos.
  - Texto branco, com o secundário em branco com opacidade menor.
- **Foco [O]:**
  - O destaque é **branco**, não azul: contorno ou brilho branco no card focado.
  - Botão focado com fundo branco e texto escuro (inversão). Botão sem foco com fundo translúcido.
- **Azul PlayStation [O]:** aparece pouco dentro da UI, no logotipo, na tela de boot e em alguns elementos da Loja e do PS Plus. É cor de marca, não de interação.
- **Símbolos dos botões [F]:**
  - No DualSense, △○✕□ ficaram monocromáticos (brancos/translúcidos), sem as cores clássicas (verde, vermelho, azul e rosa).
  - A justificativa reportada é que a forma já identifica o botão.
  - A UI segue o mesmo: glifos brancos nas dicas de botão.
- **Cor dinâmica [O]:** tons da arte focada vazam para o fundo e para os painéis translúcidos, o que dá unidade sem uma paleta fixa.

### 2.3 Forma e material
- **Cantos [O]:** cards e painéis com cantos arredondados moderados. Botões em pílula ou retângulo bem arredondado.
- **Materiais [O]:**
  - Painéis translúcidos escuros com desfoque leve (estilo vidro fosco), sobretudo no Centro de Controle e nos cartões.
  - Pouca sombra: a profundidade vem da escala e do brilho.
- **Linhas [O]:** finas e brancas, ecoando o hardware (curvas, contraste branco e preto, frestas iluminadas).
- **Textura de marca [F, fonte única]:** a GamesRadar relata que a textura das empunhaduras do DualSense é feita de microsímbolos △○✕□. A Sony não confirmou.

### 2.4 Iconografia [O]
- Ícones lineares, monocromáticos e de traço fino e uniforme, em grade quadrada.
- Os ícones da barra do Centro de Controle têm o mesmo peso visual e só variam quando ganham foco: o ícone focado ganha fundo branco e o rótulo aparece.

---

## 3. Arquitetura da informação

### 3.1 Tela inicial (Home), versão de lançamento
- **Abas Jogos e Mídia [F]** no topo à esquerda, onde aplicativos de vídeo e música ficam separados dos jogos.
- **Fileira de ícones [F]:**
  - Fica no alto da tela, em uma única linha horizontal, limitada a cerca de 8 itens recentes.
  - No fim da fileira fica a Biblioteca. Não há pastas, algo que a Kotaku criticou.
- **Card focado [O]:**
  - Fica maior que os vizinhos, e o título do jogo aparece ao lado dele.
  - Os outros cards encolhem e ficam como "ícones" quadrados.
- **Fundo [F/O]:** a arte do jogo focado ocupa a tela inteira. A troca é feita com dissolve suave, e em muitos jogos toca uma música ambiente própria.
- **Hub do jogo [F]:**
  - Descendo (↓) a partir do card focado, surgem o botão grande **Jogar**, um botão "…" com mais opções e, abaixo, Atividades, progresso, troféus, notícias e capturas.
  - A Home é um eixo vertical: a fileira de jogos fica no alto e o contexto do jogo focado vai se abrindo para baixo.
- **Topo à direita [O]:** Explorar e PlayStation Store como primeiros itens da fileira, busca, configurações, perfil (avatar) e horário.

### 3.2 Reformulação de 2026 [F, rollout parcial]
- Desde abril de 2026, alguns usuários recebem uma Home com 5 seções no lugar de Jogos e Mídia: **PlayStation Store, PlayStation Plus, Jogos, Biblioteca e Mídia**. As seções são trocadas com **L1/R1**.
- Em paralelo, a Loja em beta testa tiles maiores e um trailer que toca ao focar o jogo.
- **Leitura:** a Sony recuou da dicotomia Jogos/Mídia rumo a abas por destino. É o mesmo modelo que o Yurin já usa (LB/RB trocam aba).

### 3.3 Centro de Controle [F]
- **Toque** no botão PS abre o centro por cima do jogo. **Segurar** volta à Home.
- **Metade de cima, cartões contextuais:**
  - Atividades do jogo atual, Ajuda do Jogo (vídeos de dica), festa ou chat de voz, música e notificações.
  - Alguns cartões podem ser "fixados" em picture-in-picture ao lado do jogo.
  - Desde setembro de 2023, a Ajuda do Jogo abre um painel de detalhes à direita.
- **Faixa de baixo, barra de controles:**
  - Mostra Home, Alternador (troca rápida de jogo/app), Notificações, Game Base (amigos), Música, Acessibilidade, Som/Microfone, Rede e Energia.
  - É **personalizável**: dá para reordenar e ocultar ícones, exceto alguns fixos.
- **Atualizações:** Community Game Help (v24.03), comando de voz "Show Game Help" (v24.08) e convite para festa dentro do cartão de chat de voz (set/2024).

### 3.4 Outras áreas [O]
- **Biblioteca:**
  - Abas "Instalados" e "Sua coleção" (com PS Plus), e grade de capas com filtros e ordenação no topo.
  - Na grade, a capa focada ganha contorno branco e uma leve ampliação.
- **Configurações:**
  - Lista vertical de categorias com ícones. Cada categoria abre uma página de duas colunas, com o menu à esquerda e as opções à direita.
  - As opções seguem o padrão "rótulo + valor atual" e alternam com interruptores (toggles).
- **Loja:** integrada ao sistema (não é mais um app separado). Usa carrosséis horizontais por coleção e uma página de produto com mídia ampla no topo.
- **Notificações:** cartão pequeno que desliza no canto superior direito e some sozinho. Troféu desbloqueado é cartão com ícone e raridade.
- **Perfil e troféus:** troféus ficam dentro do perfil e do hub do jogo, e a crítica foi que ficaram escondidos.

---

## 4. Interação com controle

- **Confirmar e cancelar [F]:** ✕ confirma e ○ cancela, também no Japão (mudança anunciada em 2020 para alinhar menu e jogos).
- **Botões de sistema [F]:**
  - **PS:** toque abre o Centro de Controle e segurar leva à Home.
  - **Create** substituiu o Share: captura, clipes e transmissão. Os atalhos de toque e segurar são configuráveis.
- **Modelo de foco [O]:**
  - Sempre existe exatamente um item focado, e o foco nunca "some".
  - O direcional move entre itens vizinhos.
  - O foco lembra a última posição ao voltar a uma fileira ou tela.
  - A fileira rola para manter o foco perto da posição de leitura (esquerda), não no centro.
- **Dicas de botão [O]:** rodapé discreto com glifo e ação ("✕ Selecionar", "○ Voltar", "☰ Opções"), só com as ações possíveis na tela atual.
- **Botão Options (☰) [O]:** abre menu contextual do item focado (ex.: no jogo, as opções Informações, Gerenciar e Excluir). É o "clique direito" do console.
- **Teclado virtual [O]:**
  - Painel na parte de baixo, sem cobrir o campo.
  - Teclas grandes, com sugestões de palavras acima.
  - Atalhos nos botões de face e gatilhos (□ apaga, △ insere espaço; os gatilhos alternam maiúsculas e símbolos e movem o cursor; o mapeamento exato não foi verificado).
  - Também aceita voz e teclado USB.

---

## 5. Movimento e som

- **Transições [O]:**
  - Curtas e com desaceleração suave (ease-out): o elemento chega rápido e assenta devagar.
  - O fundo troca por dissolve cruzado, nunca por corte seco.
  - O card focado cresce com interpolação e o título entra com fade e deslocamento curto.
- **Profundidade [O]:** leve parallax e "respiração" na arte de fundo. O Centro de Controle sobe de baixo e o jogo ao fundo escurece.
- **Sons [F/O]:**
  - Sons de navegação curtos, agudos e "cristalinos" (descritos como mais nítidos que os do PS4), com um timbre diferente para mover, confirmar, voltar e erro.
  - Os temas de boot e de navegação clássicos (PS1 a PS4) voltaram em 2025 em Configurações > Aparência.
- **Háptico [O]:** o DualSense dá pulsos sutis na navegação, sincronizados ao som. A Sony não documenta isso oficialmente para os menus.
- **Boot [O]:** logotipo sobre fundo escuro, partículas e som de abertura curto. Depois vem a seleção de usuário com avatares grandes.

---

## 6. Acessibilidade [F]
- **Visão:**
  - Leitor de tela (com voz e velocidade ajustáveis, em alguns idiomas).
  - Zoom (indisponível em Remote Play, compartilhamento de tela, 8K e PS VR).
  - Inverter cores de texto e fundo (desliga o HDR) e filtros de cor.
  - Tamanho do texto, texto em negrito e redução de movimento.
- **Audição e uso:** legendas e personalização dos botões. Há também um suporte ao Access Controller, que não foi confirmado na pesquisa.

---

## 7. Críticas conhecidas [F]
- Home "um pouco poluída" (The Next Web) e UI considerada "crua" no lançamento (Tom's Guide).
- Sem pastas no lançamento e fileira curta de jogos.
- Separação Jogos/Mídia confusa, revista em 2026.
- Troféus escondidos no perfil.
- Excesso de propaganda (Explorar, Loja e PS Plus em destaque) disputando espaço com a biblioteca do usuário [O].

---

## 8. Tradução para o Yurin [P]

| Princípio do PS5 | Como aplicar no Yurin |
|---|---|
| Arte do jogo é o tema | Manter `.backdrop` com dissolve de ~400 ms e escurecimento em gradiente sob os textos; `--accent` vindo da capa (`fundo.ts`). |
| Destaque branco, não colorido | Foco = contorno branco + leve escala (1,05–1,08) + brilho; cor de marca só fora do foco. |
| Card focado maior, título ao lado | Fileira do Início: focado expande e mostra título/metadados; vizinhos menores. |
| Hub vertical do jogo | ↓ a partir do card abre Jogar, "…" e cartões (tempo de jogo, artes, manual, metadados IGDB). |
| Abas por destino (L1/R1) | Já existe (LB/RB). Manter poucas abas e nomes curtos. |
| Centro de Controle em camadas | Menu rápido: cartões contextuais no alto (jogo atual, mídia) e barra de ícones personalizável embaixo. |
| Botão Options = menu do item | Mapear Menu/Start para opções do item focado em todas as telas. |
| Dicas de botão no rodapé | Rodapé com glifos do controle conectado (Xbox/PS) e só as ações válidas. |
| Sons curtos e distintos por ação | `feedback/sons.ts`: mover, confirmar, voltar e erro com timbres distintos; vibração curta opcional. |
| Acessibilidade de sistema | Tamanho de texto, negrito, reduzir movimento e alto contraste como tokens globais. |
| Evitar as críticas | Sem propaganda; biblioteca do usuário primeiro; pastas/coleções; conquistas visíveis no hub do jogo. |

**Não copiar:** logotipos, glifos oficiais △○✕□ como identidade própria, sons da Sony, a fonte SST e a arte de boot. Use glifos de botão só como dica de entrada do controle conectado.

---

## Fontes
- SST: https://en.wikipedia.org/wiki/SST_(typeface) · https://www.monotype.com/resources/case-studies/one-typeface-93-languages-for-sony
- UX oficial (2020): https://blog.playstation.com/2020/10/15/first-look-playstation-5s-next-generation-user-experience/
- Nishino: https://mobilesyrup.com/2020/11/13/ps5-ui-breakdown-sony-vp-hideaki-nishino/ · https://wccftech.com/sony-on-ps5-ui-we-really-want-to-make-sure-the-user-can-utilize-their-time-to-engage-with-the-game/
- Sem temas, hub do jogo: https://www.tweaktown.com/news/75709/ps5s-ui-is-clean-and-functionally-layered-evolution-over-the-ps4/index.html
- Símbolos sem cor: https://www.gamesradar.com/sony-got-rid-of-the-ps5-dualsense-controller-button-colors-to-simplify-things · https://www.pushsquare.com/news/2020/11/heres_why_dualsense_ps5_controllers_face_buttons_dont_have_their_iconic_colours
- Textura do DualSense: https://gamesradar.com/ps5-controller-unboxing-goes-in-depth-with-dualsense
- Home 2026: https://www.pushsquare.com/news/2026/04/ps5-home-page-refresh-live-now-for-some-users
- Centro de Controle: https://www.playstation.com/en-us/support/games/customize-ps5-control-center/ · https://blog.playstation.com/2023/09/13/ps5-update-rolls-out-globally-with-new-accessibility-audio-and-social-feature-enhancements/ · https://blog.playstation.com/2024/09/12/ps5-system-update-adds-welcome-hub-party-share-personalized-3d-audio-profiles-adaptive-controller-charging-and-more/
- Botões: https://www.gamespot.com/articles/sony-makes-a-big-ps5-change-in-japan-swapping-the-circle-and-x-buttons-functions/1100-6482928 · https://www.playstation.com/en-bg/support/hardware/ps5-button-functions/ · https://gamespot.com/articles/ps5-controller-replaces-share-button-with-a-create/1100-6475755/
- Sons e UI clássica: https://www.videogameschronicle.com/news/ps5-menu-music/ · https://blog.playstation.com/2025/04/23/new-ps5-system-software-update-features-audio-focus-and-the-return-of-the-classic-console-ui-customizations/
- Acessibilidade: https://www.playstation.com/en-us/support/hardware/ps5-accessibility-settings/
- Críticas: https://thenextweb.com/gaming/2020/10/15/playstation-5-ui-looks-cooler-than-ps4-but-cluttered/ · https://www.tomsguide.com/features/ps5-ui-is-a-mess-heres-what-needs-fixing · https://kotaku.com/dear-sony-here-s-our-playstation-5-wishlist-1845693490
