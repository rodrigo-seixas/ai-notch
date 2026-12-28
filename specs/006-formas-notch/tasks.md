# Tarefas: Formas do notch (primeira leva)

**Entrada**: documentos de design em `specs/006-formas-notch/`
**Pré-requisitos**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Testes**: pedidos pela constituição (princípio II e regra "uma task só está concluída quando o critério de aceitação dela tem teste passando").

**Formato**: `[ID] [P?] [História] Descrição`. `[P]` = pode rodar em paralelo (arquivos diferentes, sem dependência pendente).

## Fase 1: Preparação

Nada a preparar: sem dependência nova (plan.md).

---

## Fase 2: Base (bloqueia todas as histórias)

- [x] T001 `Shape` (`pill`, `card`, `drop`) e seção `shapes` em `src-tauri/src/theme.rs`, conforme [data-model.md](./data-model.md#tema) → Tema.shape, Tema.shapes.card.*, Tema.shapes.drop.*; `src/notch/types.ts` com os mesmos campos. Testes: tema da v0.7.1 sem `shapes` continua válido com os padrões; `shape: "star"` e cada campo fora da faixa invalidam o tema com a chave no aviso; `widthTwo` menor que `width` invalida. Regras cruzadas de research.md R7, com fixture `formas-pequenas-demais.json` e a chave do campo no aviso. `shape` continua lido como texto e validado depois, para o erro ser `Field("shape")`. Fixtures `tests/fixtures/themes/formas-validas.json` e `formas-fora-da-faixa.json`
- [x] T002 [P] `shape: Option<Shape>` com leitura tolerante em `src-tauri/src/preferences.rs` → [data-model.md](./data-model.md#preferências-preferencesjson) Preferências.shape; teste: valor desconhecido vira ausente sem zerar o resto; `card` e `drop` vão e voltam iguais
- [x] T003 Forma efetiva e layout por forma em `src-tauri/src/placement.rs` (research.md R1, R4, R5 e R8): `effective_shape(prefs, theme, edge)`, com a Gota solta virando Pílula; `layout_for` recebe a forma e as linhas; tamanho do Cartão `2 × padding + linhas × rowHeight`; Gota com `layout.pill` incluindo os ombros; janela fechada com no mínimo `200 × escala + 2 × margem`. Testes: as três formas nas escalas 0,5, 0,75, 1, 1,25, 1,5 e 2, com a proporção mantida; Cartão com 1 e 4 linhas; reserva da base continua valendo; `edges_respect_a_taskbar_at_the_top` repetido com o Cartão de 4 linhas e com a Gota; `card_placement` com o layout do Cartão e da Gota dá card de pelo menos 200 px, encostado na forma, sem cobri-la e dentro da área útil
- [x] T004 Contagem de IAs no Rust em `src-tauri/src/provider.rs` (research.md R4) e `NotchState` com `shape` e `rows` em `src-tauri/src/notch_window.rs` → [data-model.md](./data-model.md#estado-do-notch-notchstate) NotchState.shape, NotchState.rows. Tabela comum `tests/fixtures/notch-rows-cases.json` conferida pelo Rust e por `src/notch/Notch.test.tsx` (`notchProviders`). Todos os caminhos que chamam `layout_for` (`apply_scale`, o `layout_of(edge)` de `settle_with_edge` e `NotchRuntime::layout`) usam a forma efetiva da borda. Testes: soltar uma Gota longe da borda dá o layout da Pílula; mudar um retrato que muda as linhas refaz o layout e a região
- [x] T004a Troca de forma e de linhas reencosta na borda em `src-tauri/src/notch_window.rs` (FR-003a): mesmo caminho de `settle_with_edge` usado no fim do redimensionamento. Testes no topo, na base e solto, nas trocas pill↔card↔drop e de 1 para 4 linhas: a forma continua encostada e dentro da área útil

**Checkpoint**: tema, preferências e layout prontos; a Pílula continua idêntica (os testes de layout da spec 002 passam sem mudança).

---

## Fase 3: Histórias 1 e 2 - Escolher a forma e Cartão (P1) 🎯 PR 1, v0.8.0

**Objetivo**: trocar de forma nas Configurações e ter o Cartão completo.

**Teste independente**: Cenário A do [quickstart](./quickstart.md).

- [x] T005 [P] [US1] Comando `set_shape` e `appearance.shape` / `appearance.shapes` em `src-tauri/src/settings_window.rs`, com a permissão em `capabilities/settings.json`; `shapeHint` com Gota e notch solto; trocar com o card aberto fecha o card. Testes: a preferência vale mais que o tema; trocar a forma recalcula o layout
- [x] T006 [P] [US1] Escolha "Forma" (Pílula, Cartão, Gota) em `src/settings/Settings.tsx` e `main.tsx`; aviso "A gota aparece quando o notch encosta no topo ou na base." com `shapeHint`; teste em `src/settings/Settings.test.tsx`: as três opções na ordem, a escolhida marcada, `setShape` chamado, escolha pelo teclado (setas no grupo, Tab) e o aviso
- [x] T007 [US2] `src/notch/CardRows.tsx` (novo): uma linha por IA com o anel, o nome, o percentual e "reinicia HH:MM" da janela do anel; sem anel, o texto de estado da pílula; sem IA, "AI Notch" (research.md R4). Testes em `src/notch/CardRows.test.tsx`: 1, 2 e 4 IAs (fixtures em `src/notch/fixtures.ts`), `needsAuth` sem leitura nunca mostra 0%, janela expirada mostra "—"
- [x] T008 [US2] `src/notch/Notch.tsx`, `notch.css`, `themeToCss.ts` e `src/App.tsx`: classe `notch-frame--shape-*`, variáveis do Cartão ([theme-shapes.md](./contracts/theme-shapes.md)), desenho a partir de `NotchState.rows`, card de detalhes aberto pela linha sob o mouse. Testes em `src/App.test.tsx` e `src/notch/themeToCss.test.ts`, inclusive: chega um estado com outra forma com o card aberto, `cardOpen` zera, e o card reabre na passada seguinte do mouse
- [x] T009 [US4] Região arredondada com o notch visível em `src-tauri/src/placement.rs` e `src-tauri/src/window_region.rs` (research.md R2): `RegionShape::RoundRect` para Pílula e Cartão, ampliada pela margem, guardando o diâmetro `2 × (r + m) × escala`; o card aberto continua com a janela inteira; o escondido continua com o traço; com o card fechado e o notch visível, `region_for` nunca devolve `None`, também no topo; `sync_region` depois de cada `set_size`. Testes: região de cada forma em 100%, 125%, 150% e 200%; um ponto a mais de `margin` do canto transparente fica fora; conferir a chamada Win32 com `cargo check --target x86_64-pc-windows-msvc`
- [x] T010 [US1] Subir a versão para 0.8.0 e rodar todas as checagens (`cargo fmt --check`, `clippy`, `cargo test`, `npm test`, `tsc`, `npm run build`, `npm run test:node`, `check-version v0.8.0`)
- [x] T011 [US1] Validação do Rodrigo no Windows: Cenário A e medição. *Validado pelo Rodrigo em 28/12/2026: todos os passos ok.*

**Notas da implementação (28/12/2026)**:
- A lista de formas das Configurações mostra só Pílula e Cartão no PR 1. A Gota entra no PR 2, com o desenho pronto. Um tema que já peça `drop` funciona no Rust (tamanho e borda), mas é desenhado como um retângulo até o PR 2.
- O caso de 4 IAs é testado no Rust (tamanho do Cartão e da janela com 4 linhas). No frontend, só Claude e Codex existem como provedores, então o desenho é testado com 0, 1 e 2 IAs. O teste de 4 linhas desenhadas entra com o terceiro provedor.
- A troca de forma e a mudança de linhas passam por `notch_window::refit`, o mesmo caminho do fim do redimensionamento.
- A revisão de QA do PR 1 achou 3 bloqueadores, todos corrigidos:
  - a linha do Cartão perdia o layout por causa do `display: contents` da área do provedor; agora há um teste que lê o CSS;
  - uma mudança no número de IAs no meio do arraste, do redimensionamento ou com o card aberto refazia o layout na hora. Agora ela espera (`RowsAction::Defer`) e é aplicada no fim do arraste, do redimensionamento ou ao fechar o card;
  - faltavam testes dessas decisões, da troca no monitor de 150% e da pílula estreita.
- O reinício nas linhas do Cartão usa a cor do texto do notch, que já tem o contraste conferido.
- A região passou a valer com o notch visível também no topo. A sobra transparente em volta da forma não segura cliques, exceto a faixa da margem.

**Checkpoint**: PR 1 mesclado em 28/12/2026 (PR 25), depois do Cenário A.

---

## Fase 4: Histórias 3 e 4 - Gota e a forma valendo em todo o app (P2) 🎯 PR 2, v0.8.1

**Objetivo**: a Gota no topo e na base, e o roteiro completo da história 4.

**Teste independente**: Cenário B do [quickstart](./quickstart.md).

- [x] T012 [P] [US3] Tabela comum `tests/fixtures/shape-drop-cases.json` (research.md R3): largura na borda, largura do corpo, altura, raio de baixo e ponto mais baixo, para 1 e 2 IAs, no topo e na base, nas escalas 1, 1,25, 1,5 e 2, com os padrões e os casos-limite `f = 0` e `w = 2(h − f)`
- [x] T013 [US3] `src/notch/shapePath.ts` (novo) com o caminho SVG da Gota, e `src/notch/DropShape.tsx` (novo) atrás do conteúdo, sem borda nem sombra no lado da tela; testes em `src/notch/shapePath.test.ts` contra a tabela de T012
- [x] T014 [US3] Gota com 3 ou mais IAs em `src/notch/Notch.tsx`: a de maior percentual entre as que têm anel, mais "+N" com `aria-label` (research.md R5); testes em `src/notch/Notch.test.tsx` com 0 a 4 IAs ("AI Notch" cabendo na largura de 1 IA), inclusive a maior sem anel; o "+N" com contraste de pelo menos 4,5:1 no tema padrão
  - Revisão de QA (28/12/2026): o "+N" desenhado, o `aria-label` e a cor do texto do tema (o par texto/fundo já passa pela conferência de contraste do tema, FR-017) ficam testados com IAs sintéticas. O cenário 5 da história 3 (o card mostra todas as IAs a partir do "+N") fica para a spec da 3ª IA: hoje só existem Claude e Codex e o caso não acontece. A largura de "AI Notch" vai para o Cenário B.
  - Também pendente para quando o tema tiver ombro maior que a margem: a alça de redimensionar da Gota abaixo do ombro (no tema padrão, ombro = margem).
- [x] T015 [US3] Polígono da Gota em `src-tauri/src/placement.rs` e `window_region.rs` (`RegionShape::Polygon`, research.md R2), conferido contra a tabela de T012; contorno ampliado com `raio + m` nas curvas convexas e `max(f − m, 0)` nos ombros, e o lado da tela até a borda da janela; testes: um ponto a mais de `margin` ao lado da ponta fica fora, nos casos `f > m` e `f ≤ m`
- [x] T016 [US4] Testes da história 4 em `src/App.test.tsx`: as três formas no modo escondido (o traço continua centrado), com os quatro efeitos e com o card aberto; trocar de forma no modo escondido mantém o notch escondido
- [x] T017 [US3] Subir a versão para 0.8.1 e rodar todas as checagens de T010 com `v0.8.1`
- [x] T018 [US3] Validação do Rodrigo no Windows: Cenário B e medição (validado pelo Rodrigo em 28/12/2026, com o instalador da correção do desenho; T011 validada no mesmo dia)

**Checkpoint**: PR 2 mesclado depois do Cenário B.

**Revisão de QA (28/12/2026)**: 6 bloqueadores, todos incorporados:
- card estreito nas formas estreitas (R8, FR-003b);
- forma desgrudando da borda na troca (T004a, FR-003a);
- geometria da Gota corrigida (R3);
- regras cruzadas do tema (R7);
- forma desconhecida no tema recusa o tema, e na preferência é ignorada (FR-003);
- Gota com o notch solto aparece como pílula, com aviso nas Configurações (história 1, cenário 3).

O número de IAs passou a ser contado pelo Rust (R4) em vez de vir de um comando do frontend.

---

## Fase 5: Acabamento

- [x] T019 Documentar `shape` e `shapes` em `specs/002-notch-base/contracts/theme-format.md` (link para [theme-shapes.md](./contracts/theme-shapes.md)) e marcar a primeira leva de P08 como entregue em `docs/personalizacao.md`

## Dependências e paralelismo

- A Fase 2 bloqueia as histórias. T002 pode rodar junto de T001.
- PR 1 antes do PR 2: a Gota usa o layout, a região e a escolha de forma do PR 1.
- Em paralelo: T005 com T006; T012 com T013.
- T004a depende de T003 e T004.

## Estratégia

- O MVP é o PR 1: troca de forma e Cartão. O Rodrigo valida se a troca agrada antes do investimento na Gota.
- Cada PR passa pela revisão do subagente `qa-engineer` antes de ser aberto, e só é mesclado depois do cenário do quickstart.
