# Tarefas: Notch escondido que aparece ao passar o mouse

**Entrada**: documentos de design em `specs/004-visibilidade-notch/`
**Pré-requisitos**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Testes**: pedidos pela constituição (princípio II e regra "uma task só está concluída quando o critério de aceitação dela tem teste passando").

**Formato**: `[ID] [P?] [História] Descrição`. `[P]` = pode rodar em paralelo (arquivos diferentes, sem dependência pendente).

## Fase 1: Preparação

- [x] T001 Adicionar o recurso `Win32_Graphics_Gdi` ao `windows-sys` em `src-tauri/Cargo.toml` e conferir que `cargo clippy --all-targets -- -D warnings` continua limpo

---

## Fase 2: Base (bloqueia todas as histórias)

- [x] T002 [P] Seção `visibility` do tema com padrões e faixas em `src-tauri/src/theme.rs` (campos `stripThickness`, `stripColor`, `revealDelayMs`, `hideDelayMs`, `snapDistance`, `effect`, `effectMs`, conforme [data-model.md](./data-model.md#seção-visibility-do-tema-opcional) → Tema.visibility.*); tema sem a seção usa os padrões; fora da faixa = tema inválido; testes com `tests/fixtures/themes/visibilidade-valida.json` e `visibilidade-fora-da-faixa.json`
- [x] T003 [P] `Visibility` nas preferências em `src-tauri/src/preferences.rs` (Preferências.visibility.mode, .edge, .effect, .restOpacity, conforme [data-model.md](./data-model.md#preferências-de-visibilidade-preferencesjson--visibility)); preferências sem o campo valem como padrão; leitura tolerante campo a campo; `restOpacity` arredondada a 0,1 e limitada a 0,3–1,0; testes: `preferences.json` da versão 0.4.1, valor desconhecido (`effect: "zoom"`, `edge: "left"`, `restOpacity: "x"`) não zera posição, tema e escala
- [x] T004 Geometria pura em `src-tauri/src/placement.rs`: `strip_rect` (traço encostado na borda, largura da pílula, região de 5 px físicos, research.md R3) e `region_for(layout, revealed, card)` (retângulos em px físicos, ou nula quando é a janela inteira); testes para topo e base em escala 1, 1,25, 1,5 e 2, incluindo o SC-003 (nenhum ponto a 6 px físicos da borda ou além está na região escondida) e o traço desenhado nunca maior que a região
- [x] T005 Módulo `src-tauri/src/window_region.rs`: `apply(window, rects)` com `CreateRectRgn`/`CombineRgn`/`SetWindowRgn` no Windows (região nula para a janela inteira; sem `DeleteObject` depois da chamada, a região passa a ser do sistema) e função vazia fora dele; registrar em `src-tauri/src/lib.rs`
- [x] T005b `sync_region` em `src-tauri/src/notch_window.rs`, chamada depois de todo `set_size`/`set_position` (`open_card`, `close_card`, `apply_scale`, `refit_to_monitor_scale`, `settle`, `apply_visibility`, segunda instância) e antes do `show()` (research.md R1); teste de `region_for` para cada caminho (card aberto no topo, escala mudada, DPI mudado)
- [x] T006 `NotchState` ganha `visibility`, `revealed` e `strip` (contrato [appearance-ipc.md](./contracts/appearance-ipc.md) e [data-model.md](./data-model.md#estado-do-notch-notchstate-spec-002-ganha)) em `src-tauri/src/notch_window.rs`, e o tipo equivalente em `src/notch/types.ts`; valores resolvidos (preferência sobre tema, FR-019); `restOpacity` padrão = `theme.opacity` arredondada e limitada (research.md R8); testes de resolução, incluindo tema com opacidade 0,2 e 0,85 e `hover` com `edge: "free"`
- [x] T007 [P] Variáveis CSS novas (`--notch-strip-thickness`, `--notch-strip-color`, `--notch-reveal-duration`, `--notch-rest-opacity`) em `src/notch/themeToCss.ts`, conforme [theme-visibility.md](./contracts/theme-visibility.md); teste em `src/notch/themeToCss.test.ts`

**Checkpoint**: tema, preferências e geometria prontos, sem mudança visível para quem está no modo sempre visível.

---

## Fase 3: História 1 - Notch escondido chamado pelo mouse (P1) 🎯 MVP

**Objetivo**: modo escondido na borda de cima, com o traço, aparecer e sumir, e cliques passando fora do traço.

**Teste independente**: ligar "Escondido", parar o mouse no traço, ver o notch aparecer; tirar o mouse e ver sumir; clicar logo abaixo do traço e o clique chegar ao app de baixo.

### Testes

- [x] T008 [P] [US1] Testes da máquina em `src/notch/reveal.test.ts` com relógio falso (research.md R4): aparece só depois de 150 ms **sem movimento**; mover dentro do traço recomeça a contagem (deslizar pela borda não arma); passagem rápida não aparece; some 600 ms depois de sair; voltar em `leaving` cancela; voltar em `hiding` reverte; card aberto segura; toque mostra na hora e some 3 s depois do último toque; resposta antiga de `set_revealed` é ignorada; com duração 0 ("Nenhum", `effectMs: 0` ou reduzir movimento) a máquina chega a `hidden` sem `transitionend`; sem `setInterval` (FR-007); modo `always` fica em `shown`; tempos vindos do estado
- [x] T009 [P] [US1] Testes do `App` em `src/App.test.tsx`: no modo `hover` só o traço é desenhado e `set_revealed(true)` é chamado antes da animação de entrada; `set_revealed(false)` só depois da saída; `pointerdown` no traço não chama `startDragging`; com `matchMedia('(prefers-reduced-motion: reduce)')` verdadeiro a duração usada é 0 (FR-014); o card de cada IA abre com o notch chamado pelo traço

### Implementação

- [x] T010 [US1] Máquina pura `src/notch/reveal.ts` (research.md R4)
- [x] T011 [US1] Traço e estados de entrada e saída em `src/App.tsx` e `src/notch/notch.css` (efeito Fade fixo nesta fase; `prefers-reduced-motion` zera as transições, R5)
- [x] T012 [US1] Comando `set_revealed` em `src-tauri/src/notch_window.rs` aplicando a região (T004, T005); no modo `hover`, a janela nasce com a região do traço, e mostrar pelo menu ou pela segunda instância volta ao traço (R1); a página não é suspensa no modo escondido (R6); registrar em `src-tauri/build.rs` e `src-tauri/capabilities/default.json`
- [x] T013 [US1] Comando `set_visibility_mode` e o controle "Modo" na seção "Aparência" de `src/settings/Settings.tsx` (textos do contrato [appearance-ipc.md](./contracts/appearance-ipc.md)); salvar (FR-018); nesta fase, ligar `hover` encosta no topo; testes em `src/settings/Settings.test.tsx` e em `src-tauri/src/settings_window.rs`
- [x] T014 [US1] **Gate no Windows**: gerar o instalador no CI e o Rodrigo roda o "Gate" de [quickstart.md](./quickstart.md#gate-t008-antes-das-histórias-2-e-3); registrar o resultado em `research.md` (R1, R5, R6). Se a região não cortar a entrada do WebView2, aplicar o plano B de R1 antes de seguir

**Checkpoint**: modo escondido no topo funcionando e validado no Windows.

**Notas da implementação do MVP (28/12/2026)**:
- T006: o estado não leva o retângulo do traço; a página desenha o traço no topo da pílula e a área de hover é a própria pílula, porque fora da região os eventos não chegam (research.md R3). A espessura desenhada é limitada a 5 px físicos em `themeToCss`.
- T007: a opacidade em repouso (`--notch-rest-opacity`) fica para a História 3 (T022); o MVP usa a opacidade do tema.
- T011: o Fade é o único efeito no MVP; o "Deslizar" e o "Nenhum" escolhidos nas Configurações chegam na História 3. Com reduzir movimento, a duração já é 0.
- T013: a seção "Aparência" tem só o "Modo" por enquanto.
- T004: `strip_region` só trata o topo; a base chega com a História 2 (T017, T018).
- Revisão de QA do código: o `pointerleave` que vem depois de um toque não esconde o notch nem fecha o card; mostrar pelo menu fecha o card antes de voltar ao traço; um toque durante o efeito não prende o notch à mostra; `reset()` pede a região fechada (idempotente). Caneta mostra na hora, como o toque.
- Para o gate T014: arrastar no modo escondido (a janela encosta no topo e pode sair de baixo do cursor) e trocar o modo durante o arraste da borda.

---

## Fase 4: História 2 - Grudar na borda de cima ou de baixo (P1)

**Objetivo**: soltar perto do topo ou da base encosta; modo escondido sempre encostado; card acima sem quadro fantasma na base.

**Teste independente**: soltar perto da base, ver o notch acima da barra de tarefas; abrir o card 10 vezes gravando a tela.

### Testes

- [x] T015 [P] [US2] Testes em `src-tauri/src/placement.rs`: `snap_edge` encosta a até `snapDistance` × escala da área de trabalho; longe das bordas no modo `always` fica `free` (FR-009); no modo `hover` vai à borda mais próxima (FR-010); barra de tarefas no topo e na base (FR-011); borda compartilhada entre monitores gruda no monitor onde foi solto; monitor desconectado vai ao topo do principal; reabrir com a barra mudada continua encostado (R7)
- [x] T016 [P] [US2] Testes com a reserva na base (`Layout.reserve_above`, [data-model.md](./data-model.md#layout-spec-002-ganha), R2): `card_placement` não muda a origem ao abrir e fechar; card maior que a reserva cresce como antes; `settle_after_move`, `decide_origin`, `clamp_origin`, `monitor_for_point` e `keep_center` contam com a pílula (o `fy` salvo é igual com e sem reserva; mudar a escala não desloca a pílula); trocar de base para topo no `settle` encolhe a janela sem mover a pílula

### Implementação

- [x] T017 [US2] `snap_edge` e a borda salva em `settle` (`src-tauri/src/notch_window.rs`, `src-tauri/src/placement.rs`), conforme Preferências.visibility.edge em [data-model.md](./data-model.md#preferências-de-visibilidade-preferencesjson--visibility); `set_visibility_mode("hover")` passa a usar a borda mais próxima
- [x] T018 [US2] Janela reservada na base e card abrindo só pela região, sem mover a janela (FR-012, R2), em `src-tauri/src/notch_window.rs` e `src-tauri/src/placement.rs`; no modo sempre visível na base, região = pílula com a margem (a reserva não segura cliques); traço e deslizar a partir da borda de baixo em `src/App.tsx` e `src/notch/notch.css`

**Notas da implementação (28/12/2026)**:
- A reserva acima da pílula na base é `CARD_RESERVE` = 320 px lógicos × escala (`placement.rs`). Card mais alto que isso faz a janela crescer para cima, como antes.
- No modo sempre visível, soltar a até 24 px do topo também encosta (FR-008). A posição padrão (8 px abaixo do topo) vale até o primeiro ajuste (arraste, tamanho ou troca de DPI), que encosta a pílula no topo.
- Risco para o Cenário B: ao trocar de borda no modo sempre visível, a janela muda de tamanho e de lugar antes de a página receber o layout novo; pode haver um quadro com a pílula fora do lugar. No modo escondido não aparece (a região é só o traço).
- Ao ligar o modo escondido, a borda fica solta (vale como topo) até o `settle`, que escolhe a mais próxima.
- O efeito "Deslizar" a partir da base chega com a História 3 (T022).

**Checkpoint**: Cenário B de [quickstart.md](./quickstart.md#cenário-b-grudar-na-borda-história-2).

---

## Fase 5: História 3 - Efeito e opacidade (P2)

**Objetivo**: escolher Nenhum, Fade ou Deslizar e a opacidade em repouso, com aviso de contraste.

**Teste independente**: trocar o efeito e a opacidade nas Configurações e ver o notch mudar; com 30%, o aviso aparece.

### Testes

- [x] T019 [P] [US3] Testes em `src/settings/Settings.test.tsx`: controles de efeito e opacidade (30 a 100, passos de 10), aviso quando `lowContrast` ligado por `aria-describedby`; teclado (Tab, setas no grupo de rádio e no controle deslizante), rótulo em cada controle e `aria-valuetext` "60%"; e em `src-tauri/src/settings_window.rs`: `set_effect`, `set_rest_opacity` (arredonda e limita, Preferências.visibility.effect e .restOpacity em [data-model.md](./data-model.md#preferências-de-visibilidade-preferencesjson--visibility)), `lowContrast` com a opacidade escolhida, pelo texto (4,5:1) e pelo anel (3:1), e o aviso da bandeja usando a mesma opacidade (R8)
- [x] T020 [P] [US3] Testes em `src/App.test.tsx`: efeito `none` troca direto; `slide` usa a direção da borda; 100% de opacidade com o mouse em cima e com o card aberto (FR-016), também no modo sempre visível

### Implementação

- [x] T021 [US3] Comandos `set_effect` e `set_rest_opacity`, e `appearance` no `SettingsView`, em `src-tauri/src/settings_window.rs` (contrato [appearance-ipc.md](./contracts/appearance-ipc.md)); registrar em `build.rs` e `capabilities/settings.json`
- [x] T022 [US3] Controles de efeito e opacidade e o aviso na seção "Aparência" de `src/settings/Settings.tsx`; efeitos Nenhum e Deslizar e a opacidade em repouso em `src/notch/notch.css` e `src/App.tsx`

**Notas da implementação (28/12/2026)**:
- Deslizar também esmaece (sai pela borda e some), para a pílula não passar por cima da barra de tarefas na base.
- O aviso de contraste do texto e do anel usa a opacidade em repouso escolhida e fica ao lado do controle de opacidade; o aviso de tema da seção Notch passa a cobrir só o card, que não usa essa opacidade (R8). Limiar do tema padrão: 90%.
- O controle de opacidade mostra o valor na hora e descarta respostas fora de ordem; o aviso fica sempre montado para o leitor de tela anunciar.
- 100% só com o mouse sobre a pílula (não na margem transparente); volta ao repouso quando o card fecha pela área transparente ou a janela é escondida.
- 100% com o mouse em cima vale também no modo sempre visível (FR-016).

**Checkpoint**: Cenário C de [quickstart.md](./quickstart.md#cenário-c-efeito-e-opacidade-história-3).

---

## Fase 6: Acabamento

- [x] T023 [P] Documentar a seção `visibility` no contrato do tema da spec 002 (`specs/002-notch-base/contracts/theme-format.md`) e no tema padrão `src-tauri/src/themes/padrao.json`
- [x] T024 Subir a versão (0.5.0 no MVP, 0.5.1 na história 2, 0.6.0 na história 3) em `package.json`, `src-tauri/Cargo.toml` e lockfiles; rodar `cargo fmt --check`, `cargo clippy`, `cargo test`, `npm test`, `npm run build` e `node scripts/check-version.mjs v0.5.0`
- [x] T025 Validação final do Rodrigo no Windows: Cenários A, B e C de [quickstart.md](./quickstart.md) (SC-001 a SC-006) _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_

---

## Dependências e ordem

- Fase 1 → Fase 2 → Fase 3 (MVP) → gate T014 → Fases 4 e 5 (podem andar em paralelo, mas mexem em `notch_window.rs`, `App.tsx` e `notch.css`, então na prática uma depois da outra) → Fase 6.
- O gate T014 é bloqueante: se a região não funcionar com o WebView2, o plano B muda a Fase 4.

## Paralelismo

- Fase 2: T002, T003 e T007 juntas; T005b depois de T004 e T005.
- Fase 3: T008 e T009 juntas, antes de T010–T013.
- Fase 4: T015 e T016 juntas. Fase 5: T019 e T020 juntas.

## Estratégia

1. **MVP** = Fases 1 a 3: modo escondido no topo, com Fade. Já resolve o pedido principal (o notch não atrapalhar).
2. Depois do gate, a História 2 traz a borda de baixo e corrige o quadro fantasma do card acima.
3. A História 3 é acabamento visual.
