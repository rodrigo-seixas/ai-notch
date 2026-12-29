# Tarefas: Notch vertical nas bordas laterais

- [x] T001 `Edge::Left` e `Edge::Right` em `src-tauri/src/preferences.rs` e `Edge` em `src/notch/types.ts`, com teste de leitura (contrato)
- [x] T002 [US1] Layout vertical e formas nas laterais em `src-tauri/src/placement.rs` (`layout_for`, `effective_shape`), com testes (FR-002, FR-003)
- [x] T003 [US1] Encaixe nas quatro bordas, troca de orientação e reabrir em `placement.rs` (`choose_edge`, `origin_at_edge`, `settle_with_edge`, `place_at_edge`, `edge_after_reopen`), com testes (FR-001, FR-004, FR-009, R9)
- [x] T004 [US1] Card ao lado em `placement.rs` (`card_placement`) e `notch_window.rs`, com testes (FR-005)
- [x] T005 [US2] Traço vertical em `strip_region` e região da forma, com testes (FR-007, FR-010)
- [x] T006 [US1] Classes `notch-frame--side/left/right` em `src/App.tsx`; anéis empilhados e textos verticais em `src/notch/notch.css` (FR-002, FR-011)
- [x] T007 [US1] Redimensionar pelo eixo vertical em `src/notch/pointer.ts` e `App.tsx`, com testes (FR-006)
- [x] T008 [US2] Traço e efeitos na lateral em `themeToCss.ts` e `notch.css`, com testes (FR-007, FR-008)
- [x] T009 Versão 0.14.0 (FR-012)
- [x] T010 Revisão do qa-engineer
- [ ] T011 Validação do Rodrigo no Windows (SC-001 a SC-003)
