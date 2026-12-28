# Tarefas: Consumo do Codex no notch

**Entrada**: documentos de design em `specs/005-provedor-codex/`
**Pré-requisitos**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Testes**: obrigatórios (constituição, princípio II: fixtures antes da integração real). Uma task só está concluída quando o critério de aceitação dela tem teste passando.

## Formato: `[ID] [P?] [História] Descrição`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependência pendente)
- **[História]**: US1 (segundo anel), US2 (estados), US3 (dois provedores no card)

## Fase 1: Preparação

**Objetivo**: confirmar a premissa do login compartilhado e preparar as fixtures.

- [ ] T001 Rodrigo: Cenário 0 do `quickstart.md` (instalar o Codex CLI, `codex login status` sem pedir login, caminho do `codex`). Se o CLI pedir login de novo, parar e rever a premissa da spec antes de seguir
- [ ] T002 [P] Fixtures sintéticas em `tests/fixtures/codex/` conforme `docs/pesquisa-provedor-codex.md` (seção 3) e `contracts/codex-app-server.md`: limites do plano pago (5 h e semana), do Free (mês), sem janelas, erro de login, `account/read` sem conta, erro com "429", campo desconhecido, saída que não é JSON, notificações intercaladas
- [ ] T003 [P] Recurso `process` do `tokio` em `src-tauri/Cargo.toml` (sem crate novo) e o executável de teste `src-tauri/src/bin/fake_codex.rs`, que responde com uma fixture escolhida por variável de ambiente, demora, sai com erro ou fecha sem responder (plan.md, Controle de Complexidade)

---

## Fase 2: Fundação (bloqueia as histórias)

- [ ] T004 `src-tauri/src/provider.rs`: `NoneReason::NotInstalled` e `Outcome::NotInstalled` (sem contar para o intervalo de 5 min, como `NoLogin`); retrato com o `provider` certo; testes das transições novas (data-model.md)
- [ ] T005 `src-tauri/src/providers.rs`: laço comum, um provedor por vez, regra de 5 min por provedor, eventos `provider://changed` por provedor, comando `get_provider_snapshots`; o Claude passa a usar o laço sem mudar o comportamento (todos os testes da spec 003 continuam passando); registrar no `lib.rs`, no `build.rs` e nas capabilities (research.md R9; contracts/provider-snapshot.md)
- [ ] T006 [P] Frontend: tipos e estado com vários retratos (`provider.ts`, `App.tsx`, `settings/types.ts`), trocando só o retrato do provedor do evento; testes

---

## Fase 3: História 2 - Entender quando o dado do Codex não é confiável (P1) 🎯 primeiro, pelo princípio II

**Teste independente**: com o Codex falso, cada fixture e cada falha do processo produz o estado e o texto esperados.

- [ ] T007 [P] [US2] `src-tauri/src/codex/response.rs`: único lugar que conhece o formato; janelas, nomes por duração, `resetsAt` em ms, plano, campos desconhecidos ignorados, mapa de erro para `Outcome` (research.md R4 e R5); testes com as fixtures (FR-009, FR-012)
- [ ] T008 [P] [US2] `src-tauri/src/codex/locate.rs`: achar `codex.exe` ou `codex.cmd` no `PATH` e o executável nativo da instalação do npm (research.md R2); testes com pastas temporárias
- [ ] T009 [US2] `src-tauri/src/codex/rpc.rs`: abrir o processo escondido só com `app-server`, enviar a sequência do contrato, ignorar notificações, casar respostas por `id`, `account/read` só depois de erro, tempo limite de 20 s, encerrar depois, saída de erro descartada, linha acima de 1 MB = ilegível, nada da saída no log; testes com o `fake_codex` para sucesso, sem login, "429", lento, sai com erro, fecha sem responder e lixo (FR-001 a FR-006, FR-017)
- [ ] T010 [US2] `src-tauri/src/codex/mod.rs`: tentativa do Codex ligada ao laço comum, persistência em `providers/codex.json` e log `codex-tentativas.log` (só horário, tipo e código); teste de que o JSON gravado não tem e-mail nem identificador de conta (FR-007, FR-008, FR-010)
- [ ] T011 [P] [US2] `src/notch/usageText.ts`: textos do Codex de `contracts/provider-snapshot.md`, com testes de cada estado e motivo

---

## Fase 4: História 1 - Ver o consumo do Codex num segundo anel (P1)

**Teste independente**: com um retrato sintético de 51% no mês, o notch mostra o segundo anel com o símbolo `{ }` e "51%", e o anel do Claude não muda.

- [ ] T012 [P] [US1] `src/notch/ProviderGlyph.tsx`: símbolos genéricos (balão para o Claude, chaves para o Codex) desenhados com a cor do texto do tema; guarda do princípio VII estendida ao arquivo (research.md R8)
- [ ] T013 [US1] `src/notch/Ring.tsx` e `src/notch/Notch.tsx`: símbolo no centro do anel, um anel por provedor com leitura, na ordem Claude e Codex, sem anel em `none` e `error`; `aria-label` com o nome do provedor; testes (FR-013, FR-014; história 1, cenários 1, 2 e 5)

---

## Fase 5: História 3 - Ver Claude e Codex no mesmo card (P2)

- [ ] T014 [US3] `src/notch/UsageCard.tsx`: uma seção por provedor, com título, janelas, rodapé e mensagem de instalação em uma linha; altura medida como antes; testes (FR-015; história 3, cenários 1 a 3)
- [ ] T015 [US3] Configurações: `SettingsView.providers` em `src-tauri/src/settings_window.rs` e duas linhas em `src/settings/Settings.tsx`, com testes (FR-016; história 3, cenário 4)

---

## Fase 6: Integração real e polimento

- [ ] T016 Revisar comentários e `contracts/` com o que foi implementado; registrar decisões novas em research.md
- [ ] T017 `/security-review` no diff (processo externo e dados de conta na resposta) e corrigir os achados reais (SC-006)
- [ ] T018 Revisão do subagente `qa-engineer` e ajustes
- [ ] T019 Versão 0.5.0 em `package.json`, `src-tauri/Cargo.toml` e lockfiles; `node scripts/check-version.mjs v0.5.0`
- [ ] T020 PR com o instalador do CI; Rodrigo valida os Cenários A, B, C e E do `quickstart.md` e mede o Cenário D por 3 dias (SC-001, SC-003, SC-004)

---

## Dependências e ordem

- T001 antes de T008 e T009 (confirma o caminho e o login).
- Fase 2 antes das histórias. US2 antes de US1 (princípio II). US3 depois de US1.
- [P] dentro de cada fase podem andar juntas.

## Estratégia

MVP = Fases 1 a 4 (anel do Codex com estados). A Fase 5 completa a leitura no card. A medição de 3 dias (Cenário D) decide se a premissa de login renovado pelo próprio Codex vale; se não valer, volta para a spec.
