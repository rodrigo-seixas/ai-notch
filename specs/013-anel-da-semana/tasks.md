# Tarefas: Anel da semana

- [x] T001 `Reading::outer_window` e `outer_ring` no retrato, com testes, em `src-tauri/src/provider.rs` (FR-001, FR-003, FR-006)
- [x] T002 [US3] Codex sem conta vira `SignedOut` em `src-tauri/src/codex/response.rs`, com os testes do Codex ajustados (FR-007)
- [x] T003 [US2] Preferência `weekRing` tolerante em `src-tauri/src/preferences.rs`; `week_ring` no estado do notch e em `appearance`; comando `set_week_ring` com permissão (FR-004)
- [x] T004 [US1] Anel duplo em `src/notch/Ring.tsx` (raios, faixa própria, rótulo com os dois percentuais, sem arco para semana reiniciada) e `outerRing` passado por `src/notch/Notch.tsx`; testes em `src/notch/weekRing.test.tsx` (FR-001, FR-002, FR-005, FR-006)
- [x] T005 [US2] Pontilhado em `src/notch/notch.css` pela classe `notch-frame--week-dotted` de `src/App.tsx`; teste em `src/App.test.tsx`
- [x] T006 [US2] Rádio "Anel da semana" em Aparência e passo do Cancelar em `src/settings/`; testes em `Settings.test.tsx` e `snapshot.test.ts`
- [x] T007 Versão 0.13.0 (FR-008)
- [x] T009 Ajustes da revisão de QA: texto do Furo encolhe com a sessão, teto de espessura com os dois anéis, trilho de fora começando no topo (pontilhado alinhado), teste do "sem conta" sumindo e do "dado antigo" na semana
- [x] T008 Validação do Rodrigo no Windows (SC-001, SC-002)

## Ajustes 0.13.1 (validação do Rodrigo)

- [x] T010 Anel da semana por fora do anel da sessão, sem mudar a sessão nem o ícone (viewBox com margem e desenho maior em `src/notch/Ring.tsx` e `notch.css`); testes em `src/notch/weekRing.test.tsx`
- [x] T011 Ícone do provedor com metade da caixa do anel (13 px no padrão em 100%) em `src/notch/Ring.tsx`
- [x] T012 `ringWidth` 3 no tema padrão (`src-tauri/src/themes/padrao.json`)
- [x] T013 Validação do Rodrigo no Windows
