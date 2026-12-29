# Tarefas: Ajustes das Configurações e IA não conectada

**Entrada**: documentos em `specs/011-ajustes-configuracoes/`

**Testes**: pedidos pela constituição.

## Fase 1: Base

- [x] T001 `src-tauri/src/theme.rs`: `usage.disconnectedHideSeconds` opcional (padrão 180, 0 a 3600); testes
- [x] T002 `src-tauri/src/provider.rs` e `providers.rs`: `disconnected_since`, `hidden` no retrato, `notch_rows` sem as escondidas; tempo do tema passado em `lib.rs`; casos novos em `tests/fixtures/notch-rows-cases.json`; testes

## Fase 2: Histórias 1 e 2 (P1)

- [x] T003 [US1] `src/settings/Settings.tsx`: Salvar troca a referência do Cancelar, não fecha e mostra "Alterações salvas"; testes
- [x] T004 [US2] `src/settings/ShortcutField.tsx`: caixas, lista de teclas, prévia, avisos e bloqueio do Salvar; testes

## Fase 3: Histórias 3 e 4 (P2)

- [x] T005 [US3] `src/settings/Settings.tsx` e `settings.css`: linha do provedor com ícone, nome, última leitura e ícone de estado; testes
- [x] T006 [US4] `src/notch/Notch.tsx`, `provider.ts`, `usageText.ts`: "!" vermelho para sem login em todas as formas; IA com `hidden` fora do notch; testes

## Fase 4: Fechamento

- [x] T007 Versão 0.11.0 em `package.json`, `src-tauri/Cargo.toml` e lockfiles; `docs/backlog-proximos.md`
- [ ] T008 Revisão do QA; todas as checagens
- [ ] T009 Validação do Rodrigo no Windows: Cenário A
