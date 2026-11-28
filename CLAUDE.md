# Yurin

Frontend de console para Windows, estilo Steam Big Picture: biblioteca de jogos (várias lojas, manuais e emuladores) com arte personalizável e scraper, mais uma camada que permite usar o PC inteiro pelo controle (mouse e teclado virtual, Brave, configurações, arquivos, menu rápido). Uso pessoal, mas preparado para publicar.

**Stack:** Tauri 2 + React 19 + TypeScript + Vite (UI) e Rust (núcleo, com SDL3 para o controle).

## Comandos
- `npm install`: dependências.
- `npm run tauri dev`: app completo (Tauri + UI).
- `npm run dev`: só a UI no navegador, porta 1420; `invoke` do Tauri não funciona aí. Com `?exemplo` na URL, mostra jogos de exemplo.
- `npm run build`: checagem de tipos (tsc) e build do Vite.
- `cargo test` (em `src-tauri`): testes do núcleo (banco, importadores, VDF).
- `cargo test -- --ignored --nocapture` (em `src-tauri`): lista os jogos da Steam instalada, quantos tempos de jogo leu, os controles que o SDL3 vê no PC, onde o Brave foi achado e áudio, Wi-Fi, monitores e planos de energia (só leitura); `arquivos_do_pc` lista os locais e copia/move numa pasta temporária (nada vai para a Lixeira).
- Preview da UI: `.claude/launch.json`, configuração "ui".
- **Caro, só com pedido explícito:** `npm run tauri build` (gera o instalador).

## Invariantes
- Nunca substituir o `explorer.exe`; o programa roda como app em tela cheia.
- Nenhuma chave de API, token ou caminho fixo no código; chaves ficam no Gerenciador de Credenciais do Windows, nunca no banco; o resto é configurável na interface.
- Nenhum texto de interface fixo no código: usar os arquivos de tradução (PT-BR).
- Nada de injeção em processos de jogos (risco de anti-cheat).
- Arquivos do usuário vão para a Lixeira, nunca são apagados em definitivo.
- Toda tela funciona com controle, teclado e mouse (ver `docs/context/DECISIONS.md`).

## Estilo
Interface e documentação em PT-BR.

## Consulta (antes de qualquer tarefa)
1. Leia `docs/context/ROUTES.md` e vá direto aos caminhos do tipo de tarefa.
2. Leia `docs/context/STATE.md` e `docs/context/DECISIONS.md` só se a tarefa depender de estado, prioridades ou escolhas de produto; `docs/context/ARCHITECTURE.md` só para mudanças que cruzam camadas.
3. Explore além disso só se a rota não cobrir o caso. Em arquivo grande, use busca e leia trechos.

## Manutenção (ao terminar trabalho relevante, sem precisar pedir)
- Atualize só os documentos afetados, antes de declarar a tarefa concluída.
- Substitua em vez de acrescentar: remova o que ficou obsoleto, as pendências concluídas e as redundâncias.
- Se descobriu um caminho novo ou uma rota errada, corrija o ROUTES.md.
- Nunca registre diário, log de sessão, raciocínio, SHAs, resultados de teste datados ou tamanhos de build.
- Respeite os limites de tamanho (~80 linhas aqui, ~2.000 tokens por arquivo em docs/context); quando chegar perto, compacte.
- Instruções novas do usuário prevalecem; atualize os documentos quando elas mudarem uma regra.

## Orquestração com subagents
O Claude principal atua como orquestrador e delega aos subagents em `.claude/agents/`:
- **pesquisador**: toda pesquisa, investigação de código ou consulta a documentação antes de mexer em algo; quando o usuário pedir, também atualiza o README e as fotos (`scripts/capturar-telas.mjs`).
- **corretor-de-erros**: erros simples e localizados. Se ele devolver um diagnóstico em vez de correção, a decisão é do orquestrador.
- **atualizador-de-contexto**: chamado ao final de tarefas que mudaram estrutura, decisões ou estado do projeto, com um resumo do que mudou; também faz o commit da tarefa (sem push).
