# Tarefas: Traço mais fácil de achar, atalho de teclado e novos efeitos

**Entrada**: documentos de design em `specs/004b-atalho-efeitos/`
**Pré-requisitos**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Testes**: pedidos pela constituição (princípio II e regra "uma task só está concluída quando o critério de aceitação dela tem teste passando").

**Formato**: `[ID] [P?] [História] Descrição`. `[P]` = pode rodar em paralelo (arquivos diferentes, sem dependência pendente).

## Fase 1: Preparação

Nada a preparar: sem dependência nova (research.md R3).

---

## Fase 2: Base (bloqueia todas as histórias)

- [ ] T001 Campos novos e padrões alterados da seção `visibility` em `src-tauri/src/theme.rs`, conforme [data-model.md](./data-model.md#temavisibility-campos-novos-e-padrões-alterados) → Tema.visibility.stripThickness, .stripLength, .stripBorderColor, .effect, .effectMs; atualizar `src-tauri/src/themes/padrao.json`; testes: tema da v0.6.0 sem os campos novos continua válido com os padrões, `stripLength: 0.1` e `stripThickness: 9` invalidam o tema, fixture nova `tests/fixtures/themes/visibilidade-004b.json`
- [ ] T002 [P] `Effect::Zoom` e `Effect::Blur` (`"zoom"`, `"blur"`) em `src-tauri/src/theme.rs` e `src/notch/types.ts`; `preferences.json` com `effect: "zoom"` passa a valer; valor desconhecido (`"dissolve"`) continua sem zerar o resto (data-model.md → Preferências.visibility.effect)

**Checkpoint**: tema e tipos prontos, sem mudança visível.

---

## Fase 3: História 1 - Traço e Fade (P1) 🎯 PR 1, v0.6.1

**Objetivo**: o Rodrigo acha o traço sem procurar e percebe o Fade.

**Teste independente**: Cenário A do [quickstart](./quickstart.md).

- [ ] T003 [US1] `strip_region` em `src-tauri/src/placement.rs` com `STRIP_REGION_PX = 8` e largura `stripLength × pílula`, centralizada (research.md R1); testes para topo e base em escala 1, 1,25, 1,5 e 2: nenhum ponto a 9 px físicos da borda ou além, nem fora da largura do traço, está na região (SC-003)
- [ ] T004 [P] [US1] `src/notch/themeToCss.ts`: `STRIP_REGION_PX = 8`, novas `--notch-strip-width` e `--notch-strip-border` ([theme-visibility-004b.md](./contracts/theme-visibility-004b.md)); teste em `src/notch/themeToCss.test.ts`
- [ ] T005 [US1] `src/notch/notch.css`: traço com largura `--notch-strip-width`, centralizado, borda interna de 1 px com `--notch-strip-border`; curva `cubic-bezier(0.4, 0, 0.2, 1)` no Fade (research.md R2); teste em `src/App.test.tsx`: o traço usa a largura e a borda do tema, e entrar e sair durante a transição só troca a classe (sem reiniciar a animação, FR-005)
- [ ] T006 [US1] Subir a versão para 0.6.1; rodar `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm test`, `npm run test:node`, `npm run build` e `node scripts/check-version.mjs v0.6.1`
- [ ] T007 [US1] Validação do Rodrigo no Windows: Cenário A e medição

**Checkpoint**: PR 1 mesclado depois do Cenário A.

---

## Fase 4: História 2 - Atalho de teclado (P2) 🎯 PR 2, v0.7.0

**Objetivo**: o notch aparece e some por um atalho gravado nas Configurações.

**Teste independente**: Cenário B do [quickstart](./quickstart.md).

- [ ] T008 [P] [US2] Módulo `src-tauri/src/shortcut.rs`: `Shortcut` com `parse` e `to_string` inversos, flags `MOD_*` e código virtual da tecla (research.md R4, data-model.md → Atalho); testes: `Ctrl+Alt+N`, `Shift+Win+F12`, `Alt+5` aceitos; `N`, `Ctrl+`, `Ctrl+Ç`, `Ctrl+F25` recusados; ordem das modificadoras normalizada
- [ ] T009 [P] [US2] `shortcut: Option<String>` nas preferências em `src-tauri/src/preferences.rs` (data-model.md → Preferências.shortcut), com leitura tolerante; testes: preferências da v0.6.0 sem o campo, texto inválido não zera posição e tema
- [ ] T010 [US2] Registro no Win32 em `src-tauri/src/shortcut.rs` (`RegisterHotKey` e `UnregisterHotKey` com `MOD_NOREPEAT` na thread principal) e tratamento de `WM_HOTKEY` no subclass de `src-tauri/src/window_region.rs`, chamando a função guardada num `OnceLock` (research.md R3); stub vazio fora do Windows; conferir com `cargo check --target x86_64-pc-windows-msvc`
- [ ] T011 [US2] Ação do atalho em `src-tauri/src/notch_window.rs` (research.md R5): com `visible = false` ou no modo sempre visível, alterna `visible` como a bandeja; no modo escondido, emite `notch://shortcut`; registrar o atalho salvo ao criar a janela; testes da decisão (função pura `shortcut_action(prefs) -> Action`)
- [ ] T012 [US2] Comandos `set_shortcut` e `clear_shortcut` em `src-tauri/src/settings_window.rs` ([shortcut-ipc.md](./contracts/shortcut-ipc.md)), com `shortcutError` e volta ao atalho anterior quando o sistema recusa; registrar em `src-tauri/build.rs`, `src-tauri/capabilities/settings.json` e `src-tauri/src/lib.rs`; testes do caminho de recusa com um registrador falso
- [ ] T013 [US2] `shortcutToggle()` na máquina de `src/notch/reveal.ts` (aparece e segura; de novo, solta e volta ao traço; card aberto fecha; arraste ignora) e escuta de `notch://shortcut` em `src/App.tsx`; testes em `src/notch/reveal.test.ts` e `src/App.test.tsx`
- [ ] T014 [US2] Gravar o atalho em `src/settings/Settings.tsx`: botão "Gravar atalho", captura pelo `KeyboardEvent.code`, Esc cancela, exibição "Ctrl + Alt + N", "Remover atalho", aviso de recusa com `role="status"` sempre montado; acessível pelo teclado; testes em `src/settings/Settings.test.tsx` (gravar, sem modificadora recusado no próprio frontend, recusa do sistema, remover, Esc)
- [ ] T015 [US2] Subir a versão para 0.7.0 e rodar todas as checagens de T006 com `v0.7.0`
- [ ] T016 [US2] Validação do Rodrigo no Windows: Cenário B

**Checkpoint**: PR 2 mesclado depois do Cenário B.

---

## Fase 5: História 3 - Zoom e Desfoque (P3) 🎯 PR 3, v0.7.1

**Objetivo**: dois efeitos novos na lista.

**Teste independente**: Cenário C do [quickstart](./quickstart.md).

- [ ] T017 [US3] `src/notch/notch.css` e `src/App.tsx`: classes `notch-frame--zoom` (escala 0,6 com origem na borda, topo ou base) e `notch-frame--blur` (desfoque de 8 px), só no estado escondido; visível sem `transform` nem `filter` (FR-015); reduzir movimento sem animação (research.md R6); testes em `src/App.test.tsx`
- [ ] T018 [P] [US3] Opções "Zoom" e "Desfoque" em `src/settings/Settings.tsx`; teste em `src/settings/Settings.test.tsx`
- [ ] T019 [US3] Subir a versão para 0.7.1 e rodar todas as checagens de T006 com `v0.7.1`
- [ ] T020 [US3] Validação do Rodrigo no Windows: Cenário C e medição

---

## Fase 6: Acabamento

- [ ] T021 Documentar os campos novos em `specs/002-notch-base/contracts/theme-format.md` (link para [theme-visibility-004b.md](./contracts/theme-visibility-004b.md)) e marcar P03 e parte de P04 como entregues em `docs/personalizacao.md`

## Dependências e paralelismo

- A Fase 2 bloqueia as histórias. As histórias são independentes entre si, mas saem em ordem (PR 1, 2 e 3), cada uma partindo da `main` depois do merge da anterior.
- Em paralelo: T001 com T002; T003 com T004; T008 com T009; T017 com T018.

## Estratégia

- O MVP é a história 1 (PR 1): resolve o que o Rodrigo pediu no teste e já pode ser publicada como 0.6.1.
- Cada PR passa pela revisão do subagente `qa-engineer` antes de ser aberto, e só é mesclado depois do cenário do quickstart.
