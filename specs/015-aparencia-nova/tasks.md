# Tarefas: Tamanhos padronizados e nova tela de Aparência

- [x] T001 [US1] `--ring-size` e `--notch-logo-size` iguais em todas as formas em `src/notch/themeToCss.ts`, com testes (FR-001, FR-002)
- [x] T002 [US1] Percentual do Furo em HTML na fonte do tema e anel maior em `src/notch/Ring.tsx` e `notch.css`; furo padrão de 64 px em `src-tauri/src/theme.rs` e `tests/fixtures/shape-parts-cases.json` (FR-001)
- [x] T003 [US1] Ícone do app fora da Pílula, do Dividido e do Líquido em `src/notch/Notch.tsx` (FR-003)
- [x] T004 [US2] `preview_state` no Rust e `preview` na visão das Configurações, com teste (FR-004)
- [x] T005 [US2] `src/settings/Preview.tsx` com "Testar animação" e legenda; testes em `Settings.test.tsx` (FR-004)
- [x] T006 [US2] Aparência em cartões, segmentos, pílulas e sliders em `src/settings/Settings.tsx`, `ShapeIcon.tsx` e `settings.css` (FR-005, FR-006, FR-008)
- [x] T007 [US2] Rodapé com "Alterações pendentes", "Descartar" e "Salvar alterações" (FR-007)
- [x] T008 Versão 0.15.0
- [x] T009 Revisão do qa-engineer
- [x] T011 Ajustes da revisão: validação do tema e linha de 34 px (FR-009, `src-tauri/src/theme.rs`); janela dentro da área de trabalho (FR-010, `src-tauri/src/settings_window.rs`); slider de tamanho com rascunho e Descartar que volta o tamanho (`src/settings/Settings.tsx`); alto contraste (FR-011) e foco mantido com `aria-disabled` (FR-008, `src/settings/settings.css`, `src/settings/Preview.tsx`); pré-visualização com as linhas novas (`src-tauri/src/providers.rs`); teste do FR-001 pelo CSS (`src/notch/weekRing.test.tsx`)
- [ ] T010 Validação do Rodrigo no Windows (SC-001, SC-002)
