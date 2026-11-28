# Yurin

**Transforma o PC com Windows num console.** O Yurin é uma tela inicial em tela cheia, feita para usar do sofá com o controle: todos os seus jogos num lugar só, com arte bonita, e um jeito de usar o resto do computador (navegador, arquivos, configurações) sem precisar levantar para pegar o mouse.

![Tela inicial do Yurin](docs/imagens/inicio.jpg)

> As fotos usam jogos de exemplo, com arte gerada só para demonstração.

## Todos os jogos num lugar só

O Yurin encontra sozinho os jogos instalados pela **Steam, Epic Games, GOG, EA, Ubisoft e Battle.net**. Jogos de outros lugares e programas comuns podem ser adicionados à mão, e os **emuladores** entram com as ROMs organizadas por console.

Na tela inicial ficam os jogos que você jogou por último. O jogo em foco cresce, a tela inteira ganha as cores da arte dele e, logo abaixo, aparece o resumo: botão de jogar, quanto tempo você já jogou, as artes e as informações do jogo.

![Trocando de jogo, o fundo e o resumo mudam junto](docs/imagens/inicio-outro-jogo.jpg)

A **Biblioteca** mostra tudo em capas, com a loja de cada jogo.

![Biblioteca](docs/imagens/biblioteca.jpg)

## Arte do seu jeito

Capa, fundo, logo e ícone de cada jogo podem ser trocados. O Yurin busca as imagens na internet (SteamGridDB para jogos de PC, ScreenScraper para ROMs) e as informações de cada jogo, como gênero, data de lançamento e nota (IGDB).

## Opções de qualquer coisa num botão

O botão **Menu/Start** do controle abre as opções do que estiver em foco: jogar, ver detalhes, favoritar, mudar a arte e buscar informações. No teclado é o **F2**, e no mouse, o clique direito.

![Opções do jogo em foco](docs/imagens/opcoes.jpg)

## Menu rápido, por cima de qualquer coisa

O botão **Guia** (o do meio do controle) abre o menu rápido sobre o jogo ou o programa que estiver aberto. Ali aparecem:

- o jogo em andamento, há quanto tempo você está jogando e o botão para fechá-lo;
- o programa da frente, com o mouse virtual e um botão para fechar a janela;
- a música que está tocando no Windows, com voltar, pausar e avançar;
- uma barra de atalhos (voltar ao jogo, abrir o Yurin, trocar de janela, teclado virtual e silenciar), que você pode reordenar ou esconder nas Configurações.

Segurar o Guia abre direto a troca de janelas, como o Alt+Tab.

![Menu rápido](docs/imagens/menu-rapido.jpg)

## O PC inteiro pelo controle

- **Mouse virtual:** o analógico vira o ponteiro do mouse em qualquer programa.
- **Teclado virtual:** para digitar com o controle, com acentos e ç.
- **Web:** abre o navegador Brave em tela cheia, pronto para o controle.
- **Arquivos:** navega pelas pastas, copia, move e manda para a Lixeira. O Yurin nunca apaga nada em definitivo.
- **Sistema:** Wi-Fi, som, tela e energia em telas próprias, além de atalhos para as configurações do Windows.

![Teclado virtual](docs/imagens/teclado.jpg)

## Feito para o sofá

Tudo funciona com controle (Xbox, PlayStation e outros), teclado ou mouse. As dicas no rodapé mostram só os botões que fazem algo naquela tela, com os símbolos do controle que está ligado. Sons curtos e uma vibração leve confirmam cada ação; os dois podem ser desligados.

Nas **Configurações** há também opções de acessibilidade: texto maior, texto em negrito, menos animação e alto contraste.

![Configurações](docs/imagens/configuracoes.jpg)

## Sem riscos para os jogos

O Yurin não mexe dentro dos jogos, então não esbarra em sistemas anti-cheat. Ele também não substitui a área de trabalho do Windows: é um programa que você abre e fecha quando quiser.

## Situação

O projeto está em desenvolvimento, para uso pessoal, e ainda não tem instalador pronto. A interface está em português do Brasil.

---

<sub>Para desenvolvedores: feito com Tauri, React e Rust. Detalhes de como rodar e da organização do código estão em `CLAUDE.md` e em `docs/context/`. As fotos deste README saem de `node scripts/capturar-telas.mjs` (com `npm run dev` rodando).</sub>
