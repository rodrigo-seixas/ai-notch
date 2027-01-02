# Tarefas: Traço mais fácil de achar, atalho de teclado e novos efeitos

**Entrada**: documentos de design em `specs/004b-atalho-efeitos/`
**Pré-requisitos**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Testes**: pedidos pela constituição (princípio II e regra "uma task só está concluída quando o critério de aceitação dela tem teste passando").

**Formato**: `[ID] [P?] [História] Descrição`. `[P]` = pode rodar em paralelo (arquivos diferentes, sem dependência pendente).

## Fase 1: Preparação

Nada a preparar: sem dependência nova (research.md R3).

---

## Fase 2: Base (bloqueia todas as histórias)

- [x] T001 Campos novos e padrões alterados da seção `visibility` em `src-tauri/src/theme.rs`, conforme [data-model.md](./data-model.md#temavisibility-campos-novos-e-padrões-alterados) → Tema.visibility.stripThickness, .stripLength, .stripBorderColor, .effect, .effectMs; atualizar `src-tauri/src/themes/padrao.json`; testes: tema da v0.6.0 sem os campos novos continua válido com os padrões, `stripLength: 0.1` e `stripThickness: 9` invalidam o tema, `stripBorderColor` inválida também invalida; os padrões 5 e 320 conferidos no `padrao.json`; fixture nova `tests/fixtures/themes/visibilidade-004b.json`

**Checkpoint**: tema e tipos prontos, sem mudança visível.

---

## Fase 3: História 1 - Traço e Fade (P1) 🎯 PR 1, v0.6.1

**Objetivo**: o Rodrigo acha o traço sem procurar e percebe o Fade.

**Teste independente**: Cenário A do [quickstart](./quickstart.md).

- [x] T003 [US1] `strip_region` em `src-tauri/src/placement.rs` com `STRIP_REGION_PX = 8` e largura `stripLength × pílula`, centralizada (research.md R1); testes para topo e base em escala 1, 1,25, 1,5 e 2: nenhum ponto a 9 px físicos da borda ou além, nem fora da largura do traço, está na região (SC-003); tabela de casos (escala, largura, `stripLength`) em `tests/fixtures/strip-width-cases.json`, usada também pelo teste do T004, para a largura bater nos dois lados
- [x] T004 [P] [US1] `src/notch/themeToCss.ts`: `STRIP_REGION_PX = 8`, novas `--notch-strip-width` e `--notch-strip-border` ([theme-visibility-004b.md](./contracts/theme-visibility-004b.md)); teste em `src/notch/themeToCss.test.ts` com a tabela de `tests/fixtures/strip-width-cases.json`
- [x] T005 [US1] `src/notch/notch.css`: traço com largura `--notch-strip-width`, centralizado, borda interna de 1 px com `--notch-strip-border`; curva `cubic-bezier(0.4, 0, 0.2, 1)` no Fade (research.md R2); teste em `src/App.test.tsx`: o traço usa a largura e a borda do tema, e entrar e sair durante a transição só troca a classe (sem reiniciar a animação, FR-005)
- [x] T006 [US1] Subir a versão para 0.6.1; rodar `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm test`, `npm run test:node`, `npm run build` e `node scripts/check-version.mjs v0.6.1`
- [x] T007 [US1] Validação do Rodrigo no Windows: Cenário A e medição

**Notas da implementação (28/12/2026)**:
- A largura do traço usa a mesma conta nos dois lados (`strip_region` no Rust e `stripBox` no frontend), conferida pela tabela `tests/fixtures/strip-width-cases.json` com arredondamento meio-para-cima.
- A borda de destaque tem 1 px físico em qualquer DPI; os cantos do traço são arredondados em até 1 px.
- A fixture de estado do frontend mantém `effectMs: 180` para os testes de tempo; o padrão real (320 ms) vem do tema.

**Checkpoint**: PR 1 mesclado depois do Cenário A.

---

## Fase 4: História 2 - Atalho de teclado (P2) 🎯 PR 2, v0.7.0

**Objetivo**: o notch aparece e some por um atalho gravado nas Configurações.

**Teste independente**: Cenário B do [quickstart](./quickstart.md).

- [x] T008 [P] [US2] Módulo `src-tauri/src/shortcut.rs`: `Shortcut` com `parse` e `to_string` inversos, flags `MOD_*` e código virtual da tecla (research.md R4, data-model.md → Atalho); testes: `Ctrl+Alt+N`, `Shift+Win+F11`, `Alt+5` aceitos; `N`, `Ctrl+`, `Ctrl+Ç`, `Ctrl+F25`, `Ctrl+F12`, `Ctrl+Alt+Q`, `Ctrl+Alt+2` recusados; ordem das modificadoras normalizada
- [x] T009 [P] [US2] `shortcut: Option<String>` nas preferências em `src-tauri/src/preferences.rs` (data-model.md → Preferências.shortcut), com leitura tolerante; testes: preferências da v0.6.0 sem o campo, texto inválido não zera posição e tema
- [x] T010 [US2] Registro no Win32 em `src-tauri/src/shortcut.rs` atrás de um trait `Registrar` (o real usa `RegisterHotKey`/`UnregisterHotKey` com `MOD_NOREPEAT`, chamado direto na thread principal; o falso serve aos testes) e `WM_HOTKEY` no subclass de `src-tauri/src/window_region.rs`, filtrado por `HOTKEY_ID`, que só agenda a ação (spawn mais `run_on_main_thread`) e retorna 0 (research.md R3); stub vazio fora do Windows; conferir com `cargo check --target x86_64-pc-windows-msvc`
- [x] T011 [US2] Ação do atalho em `src-tauri/src/notch_window.rs` (research.md R5): com `visible = false` ou no modo sempre visível, alterna `visible` como a bandeja; no modo escondido, emite `notch://shortcut`; registrar o atalho salvo ao criar a janela; guardar no runtime a falha do registro da abertura (data-model.md → Estado do atalho no runtime); testes da função pura `shortcut_action(prefs, dragging) -> Action` nos quatro casos de research.md R5, incluindo arrastando → `Ignore` e escondido + fechado pela bandeja → visível e inteiro (US2, cenário 4)
- [x] T012 [US2] Comandos `set_shortcut`, `clear_shortcut`, `pause_shortcut` e `resume_shortcut` em `src-tauri/src/settings_window.rs` ([shortcut-ipc.md](./contracts/shortcut-ipc.md)), na ordem soltar, registrar e voltar ao anterior se falhar; `get_settings` traz `shortcutError: "in_use"` da abertura; registrar em `src-tauri/build.rs`, `src-tauri/capabilities/settings.json` e `src-tauri/src/lib.rs`; testes com o registrador falso: a recusa mantém o anterior, a mesma combinação não dá `in_use`, `clear_shortcut` solta, a falha da abertura aparece no `get_settings`
- [x] T013 [US2] `shortcutToggle()` com a flag `shortcutHold` na máquina de `src/notch/reveal.ts` (research.md R5) e escuta de `notch://shortcut` em `src/App.tsx`; testes em `src/notch/reveal.test.ts`: (a) fica visível sem o mouse; (b) o mouse entra e sai, e o notch some; (c) card aberto + atalho esconde e fecha o card; (d) atalho em `arming`, `leaving` ou `hiding` mostra; (e) atalho com o notch mostrado pelo mouse esconde (US2, cenário 8); (f) fechar o card não solta `shortcutHold`
- [x] T014 [US2] Gravar o atalho em `src/settings/Settings.tsx`, `src/settings/types.ts` e `src/settings/main.tsx`:
  - botão "Gravar atalho", que chama `pause_shortcut`;
  - captura pelo `KeyboardEvent.code`, com `preventDefault`;
  - Tab e Shift+Tab nunca são capturados, e as modificadoras sozinhas não encerram a gravação;
  - Esc e a perda de foco cancelam e chamam `resume_shortcut`;
  - texto num `aria-live`: "Gravando: aperte a combinação, Esc cancela. Se nada aparecer, a combinação pode estar em uso por outro app";
  - exibição "Ctrl + Alt + N";
  - "Remover atalho", com o foco voltando ao botão de gravar;
  - aviso de recusa com `role="status"` sempre montado (FR-008, FR-010a);
  - testes em `src/settings/Settings.test.tsx`: gravar, sem modificadora e AltGr recusados no frontend, recusa do sistema, aviso da abertura, remover, Esc, perda de foco e Tab
- [x] T015 [US2] Subir a versão para 0.7.0 e rodar todas as checagens de T006 com `v0.7.0`
- [x] T016 [US2] Validação do Rodrigo no Windows: Cenário B _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_

**Notas da implementação (28/12/2026)**:
- "Arrastando" é o botão principal do mouse apertado no momento do atalho, em qualquer lugar da tela; no frontend, o atalho também é ignorado durante arraste e redimensionamento.
- A gravação fica num botão próprio (`src/settings/ShortcutField.tsx`), com rótulo fixo e `aria-pressed`; Enter e Espaço durante a gravação contam como tecla não aceita.
- A revisão de QA achou dois bloqueadores, os dois corrigidos: fechar a janela no meio da gravação deixava o atalho solto, e um texto inválido durante a pausa não religava o anterior. O aviso passou a separar "a combinação nova está em uso" (o anterior continua) de "o atalho salvo não está funcionando".
- O stub fora do Windows aceita qualquer registro; o comportamento real só é verificado no Cenário B.

- **Validação do Rodrigo (28/12/2026):** o atalho funcionou no Windows, mas "não é neste formato de funcionalidade" que ele vai querer. Fica como está por enquanto. Vamos voltar nele mais para a frente, numa spec própria (registrado em `docs/personalizacao.md`).

**Checkpoint**: PR 2 mesclado em 28/12/2026 (PR 23).

---

## Fase 5: História 3 - Zoom e Desfoque (P3) 🎯 PR 3, v0.7.1

**Objetivo**: dois efeitos novos na lista.

**Teste independente**: Cenário C do [quickstart](./quickstart.md).

- [x] T002 [P] [US3] `Effect::Zoom` e `Effect::Blur` (`"zoom"`, `"blur"`) em `src-tauri/src/theme.rs` e `src/notch/types.ts` (FR-012); `preferences.json` com `effect: "zoom"` passa a valer e volta igual na reabertura (US3, cenário 5); valor desconhecido (`"dissolve"`) continua sem zerar o resto (data-model.md → Preferências.visibility.effect)
- [x] T017 [US3] `src/notch/notch.css` e `src/App.tsx`: classes `notch-frame--zoom` (escala 0,6 com origem na borda, topo ou base) e `notch-frame--blur` (desfoque de 8 px só nas fases de transição; em `hidden`, `visibility: hidden` sem filtro, research.md R6); visível sem `transform` nem `filter` (FR-015); reduzir movimento sem animação (research.md R6); testes em `src/App.test.tsx`
- [x] T018 [P] [US3] Opções "Zoom" e "Desfoque" em `src/settings/Settings.tsx`; teste em `src/settings/Settings.test.tsx`
- [x] T019 [US3] Subir a versão para 0.7.1 e rodar todas as checagens de T006 com `v0.7.1`
- [x] T020 [US3] Validação do Rodrigo no Windows: Cenário C e medição. *Validado pelo Rodrigo em 28/12/2026: Cenário C ok; a medição de memória não bateu a meta e ele vai repetir com mais detalhes depois.*

---

**Notas da implementação (28/12/2026)**:
- O Desfoque é uma transição contínua, como o Fade, e não uma animação com `@keyframes`, para voltar do ponto onde estava quando o mouse sai e entra no meio do efeito. Escondido, o notch fica com `visibility: hidden` e não é pintado (research.md R6, ajustado).
- O desfoque de 8 px vem de `themeToCss.ts` (`--notch-blur`), por causa da guarda de px escrito à mão no CSS.
- O valor desconhecido dos testes passou de `"zoom"` para `"dissolve"`.

## Fase 6: Acabamento

- [x] T021 Documentar os campos novos em `specs/002-notch-base/contracts/theme-format.md` (link para [theme-visibility-004b.md](./contracts/theme-visibility-004b.md)) e marcar P03 e parte de P04 como entregues em `docs/personalizacao.md`

## Dependências e paralelismo

- A Fase 2 (só T001) bloqueia as histórias. T002 saiu da base e entra no PR 3, para o tema não aceitar `zoom` antes de o efeito existir. As histórias são independentes entre si, mas saem em ordem (PR 1, 2 e 3), cada uma partindo da `main` depois do merge da anterior.
- Em paralelo: T003 com T004; T008 com T009; T017 com T018.

## Estratégia

- O MVP é a história 1 (PR 1): resolve o que o Rodrigo pediu no teste e já pode ser publicada como 0.6.1.
- Cada PR passa pela revisão do subagente `qa-engineer` antes de ser aberto, e só é mesclado depois do cenário do quickstart.
