# Tarefas: Efeito Dissolver

**Entrada**: documentos em `specs/009-efeito-dissolver/`

**Testes**: pedidos pela constituição.

## Fase 1: Base

- [x] T001 `src-tauri/src/theme.rs`: `Effect::Dissolve`; testes em `theme.rs` e `preferences.rs` (o valor é lido e gravado; o teste de valor inválido passa a usar outro texto) (research.md R3)
- [x] T002 [P] `src/notch/dissolve.ts`: `DissolveAnimator` com relógio injetável e `dissolveIntercept(p)`; testes: vai de 0 a 1 na duração, inversão no meio parte do ponto atual com tempo proporcional, duração 0 vai direto ao fim (research.md R2)

## Fase 2: História 1 (P1)

- [x] T003 [US1] `src/notch/DissolveFilter.tsx` e `src/App.tsx`: filtro escondido; classe `notch-frame--dissolve`; laço de quadros só enquanto anima; atributo `data-dissolving`; testes em `App.test.tsx` (filtro só durante a animação; parado, sem filtro)
- [x] T004 [US1] `src/notch/notch.css`: opacidade não anima no Dissolver; `filter: url(#notch-dissolve)` só com `data-dissolving`; escondido sem pintura; reduzir movimento sem filtro
- [x] T005 [P] [US1] `src/notch/types.ts` e `src/settings/Settings.tsx`: "dissolve" e o rótulo Dissolver; teste da lista de efeitos
- [ ] T006 Revisão do QA; todas as checagens
- [ ] T007 Validação do Rodrigo no Windows: Cenário A
