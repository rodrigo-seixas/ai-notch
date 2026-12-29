# Tarefas: Consumo do Grok no notch

**Entrada**: [spec.md](./spec.md), [plan.md](./plan.md), [research.md](./research.md), [contracts/grok-agent-stdio.md](./contracts/grok-agent-stdio.md)

**Testes**: pedidos pela spec (SC-002). Cada tarefa só está concluída com o teste do critério passando.

## Fase 1: Preparação

- [x] T001 Respostas sintéticas do Grok, no formato da sonda do Windows, em `tests/fixtures/grok/` (15 arquivos e `LEIA-ME.md`)
- [x] T002 Versão 0.12.0 em `package.json`, `package-lock.json`, `src-tauri/Cargo.toml` e `src-tauri/Cargo.lock` (FR-009)

## Fase 2: Base

- [x] T003 Processo escondido e JSON-RPC num módulo comum, `src-tauri/src/cli_rpc.rs`, usado por `src-tauri/src/codex/rpc.rs` sem mudar o comportamento (research.md R5)

## Fase 3: História 1, ver o consumo semanal do Grok (P1)

**Teste independente**: com 40% sintético, o notch mostra o anel do Grok com 40% e o card mostra "Semana" e o reinício.

- [x] T004 [US1] Interpretador da cota em `src-tauri/src/grok/response.rs` (percentual, reinício, nome da janela, plano, formato antigo, acima de 100) com testes
- [x] T005 [US1] Localizar `grok.exe`/`grok.cmd` no PATH em `src-tauri/src/grok/locate.rs` com testes
- [x] T006 [US1] Conversa `initialize` + `_x.ai/billing` em `src-tauri/src/grok/rpc.rs`, com o Grok falso conferindo que nenhum outro método é pedido (FR-002)
- [x] T007 [US1] `attempt` e `from_rpc` em `src-tauri/src/grok/mod.rs`; Grok em `ORDER` e no `attempt` de `src-tauri/src/providers.rs`
- [x] T008 [US1] `PROVIDER_ORDER` com o Grok e `isCliProvider` em `src/notch/provider.ts`; terceiro anel em `src/notch/Notch.tsx`; testes em `src/notch/grok.test.tsx`

## Fase 4: História 2, quando o dado do Grok não é confiável (P1)

- [x] T009 [US2] Erros classificados (login, limite, método inexistente, outro) em `src-tauri/src/grok/response.rs`; cada fixture até o `Outcome` em `src-tauri/src/grok/mod.rs` (SC-002)
- [x] T010 [US2] Grok com a regra do Codex no notch (`notch_rows` em `src-tauri/src/provider.rs` e `notchProviders`), com casos novos em `tests/fixtures/notch-rows-cases.json`
- [x] T011 [US2] Textos do Grok (rodapé, notch sem anel) em `src/notch/usageText.ts`, testados em `src/notch/grok.test.tsx`
- [x] T012 [US2] Um Grok lento não atrasa os avisos do Claude e do Codex: teste em `src-tauri/src/providers.rs` (FR-007, SC-003)

## Fase 5: História 3, Grok nas Configurações (P2)

- [x] T013 [US3] Linha do Grok nas Configurações em `src/notch/usageText.ts` (`settingsLine`), testada em `src/notch/grok.test.tsx`

## Fase 6: Acabamento

- [x] T014 Teste que proíbe o código do app de citar a pasta de login do Grok e o endereço interno, em `src-tauri/src/grok/mod.rs` (FR-001)
- [x] T016 Ajustes da revisão de QA: `Outcome::SignedOut` em `src-tauri/src/provider.rs`, classificação mais estreita e erro no `initialize` como falha em `src-tauri/src/grok/`, teste de ponta a ponta e de vazamento em `src-tauri/src/providers.rs`, rótulo do anel sozinho em `src/notch/Notch.tsx`, linha do Grok testada em `src/settings/Settings.test.tsx` (research.md R6)
- [x] T015 Validação do Rodrigo no Windows com a conta real ([quickstart.md](./quickstart.md), SC-001)

## Dependências

T001 → T004 a T009. T003 → T006. T007 → T010 e T012. T008 → T011 e T013. T015 por último.
