# Plano de Implementação: Notch base com modelo de tema

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-26 | **Spec**: [spec.md](./spec.md)

**Nota**: este documento é preenchido pelo comando `/speckit-plan`. Toda a documentação do projeto é em português (Brasil).

## Resumo

Colocar o notch na tela pela primeira vez: uma janela do Tauri transparente, do tamanho da pílula, sempre por cima e fora da barra de tarefas, que o usuário arrasta pelo meio e redimensiona pela borda. Posição (relativa ao monitor), escala, visibilidade e início com o Windows ficam num `preferences.json`. Toda a aparência vem de um tema em JSON validado no Rust; o tema padrão é embutido e segue o mesmo caminho dos temas do usuário. O maior risco é a memória com o WebView2, tratado como gate logo na primeira tarefa ([research.md, R6](research.md#r6-memória-abaixo-de-50-mb-risco-principal)).

## Contexto Técnico

**Linguagem/Versão**: Rust estável (edição 2024), TypeScript 5, React 19

**Dependências principais**: `tauri` 2 (janela transparente, bandeja, menus com itens marcáveis e submenu); `tauri-plugin-autostart` 2.x (novo); `serde` com `derive` e `serde_json` (já presente); Vitest e jsdom (novos, só no desenvolvimento). Os plugins da spec 001 continuam: single-instance, updater e notification.

**Armazenamento**: `preferences.json` em `app_config_dir` e temas do usuário em `<app_config_dir>/themes/*.json` (gravação atômica; ver data-model.md)

**Testes**: `cargo test` (lógica pura: tema, contraste, posição, escala, início automático e preferências); Vitest (tema → variáveis CSS; arrastar × redimensionar × clique); quickstart manual no Windows

**Plataforma alvo**: Windows 10 e 11, um ou mais monitores, escalas de 100% a 200%

**Tipo de projeto**: app desktop (Tauri)

**Metas de desempenho**: menos de 50 MB de memória e menos de 1% de CPU com o notch parado; notch na tela em menos de 2 s; arraste sem pulos a 60 Hz

**Restrições**: nenhum valor visual fixo no código (princípio VII); nenhum timer ou animação em repouso; uma única janela e um único WebView; cliques fora da pílula vão para o app de baixo

**Escala/Escopo**: 1 janela, 1 tema padrão, 5 histórias, cerca de 30 tarefas

## Verificação da Constituição

*GATE: precisa passar antes da pesquisa da Fase 0 e ser reavaliado depois do design da Fase 1.*

| Princípio | Como esta feature atende | Status |
|---|---|---|
| I. Credenciais só leitura | Não toca em credenciais | ✅ N/A |
| II. Fixtures antes da integração | Não há provedor. Temas e preferências de teste são fixtures sintéticas em `tests/fixtures/themes/` | ✅ |
| III. Honestidade do dado | Nesta feature, a pílula mostra só a identidade do app, sem número de consumo inventado (FR-018) | ✅ |
| IV. Leveza e simplicidade | Gate de memória na primeira tarefa; nada roda em repouso; sem plugin de terceiros para cliques ou estado da janela (R1, R3) | ⚠️ Risco medido: R6 |
| V. Qualidade e WCAG | Contraste calculado e avisado (FR-015); lógica testada em funções puras; quickstart cobre o que depende do Windows | ✅ |
| VI. Rastreabilidade | Métricas de memória, CPU e tempo de abertura registradas no PR | ✅ |
| VII. Personalização como diferencial | Tema JSON validado; o padrão passa pelo mesmo caminho; variáveis CSS; posição, escala e tema salvos | ✅ |

**Reavaliação depois do design**: sem violações. O único ponto de atenção é a memória (IV), coberto pelo gate da primeira tarefa e pela ordem de mitigação de R6.

## Estrutura do Projeto

### Documentação (desta feature)

```text
specs/002-notch-base/
├── plan.md
├── research.md          # R1 a R7
├── data-model.md        # Tema, Preferências, decisão de posição
├── quickstart.md        # Cenários 0 e A a E
├── contracts/
│   ├── theme-format.md  # Formato do tema v1 e variáveis CSS
│   ├── ipc.md           # Comandos e eventos entre frontend e Rust
│   └── tray-menu.md     # Menu da bandeja ampliado
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Código-fonte (raiz do repositório)

```text
src/
├── main.tsx
├── App.tsx                  # Monta o Notch com o estado vindo do Rust
├── notch/
│   ├── Notch.tsx            # Pílula; só variáveis CSS, nenhum valor visual fixo
│   ├── notch.css
│   ├── themeToCss.ts        # Tema → variáveis CSS (testado)
│   ├── pointer.ts           # Meio = arrastar, borda = redimensionar, clique < 4 px (testado)
│   └── *.test.ts
src-tauri/
├── src/
│   ├── lib.rs               # Setup: preferências, tema, janela, bandeja, autostart, laço do updater
│   ├── theme.rs             # Parse, validação e contraste (testado)
│   ├── themes/padrao.json   # Tema padrão embutido
│   ├── preferences.rs       # Leitura e gravação atômica, padrões, arquivo corrompido (testado)
│   ├── placement.rs         # Decisão de posição, ajuste à tela, escala (testado)
│   ├── notch_window.rs      # Cria e posiciona a janela; comandos get_notch_state, set_scale e drag_finished
│   ├── autostart.rs         # Regra da primeira execução (testada) + plugin
│   ├── tray.rs              # Menu ampliado (contracts/tray-menu.md)
│   └── update.rs            # Sem mudança
├── capabilities/default.json   # Permissões mínimas da janela do notch
├── windows/hooks.nsh           # Remove a entrada de início automático na desinstalação
└── tauri.conf.json
tests/fixtures/themes/          # Temas válidos e inválidos para os testes
```

**Decisão de estrutura**: a lógica fica em módulos Rust puros (`theme`, `preferences`, `placement`, `autostart`), testados sem janela; `notch_window.rs` e `tray.rs` só ligam essa lógica ao Tauri, como `update.rs` na spec 001. O frontend fica numa pasta `notch/` para receber, nas próximas specs, as formas e o conteúdo.

## Controle de Complexidade

Sem violações a justificar.
