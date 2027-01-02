# Tarefas: Consumo do Codex no notch

**Entrada**: documentos de design em `specs/005-provedor-codex/`
**Pré-requisitos**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Testes**: obrigatórios (constituição, princípio II: fixtures antes da integração real). Uma task só está concluída quando o critério de aceitação dela tem teste passando.

## Formato: `[ID] [P?] [História] Descrição`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependência pendente)
- **[História]**: US1 (segundo anel), US2 (estados), US3 (dois provedores no card)

## Fase 1: Preparação

**Objetivo**: confirmar a premissa do login compartilhado e preparar as fixtures.

- [x] T001 Rodrigo (preparação, sem teste automatizado): Cenário 0 do `quickstart.md` (instalar o Codex CLI, `codex login status` sem pedir login, caminho do `codex`). Se o CLI pedir login de novo, parar e rever a premissa da spec antes de seguir. **Feito em 27/12/2026**: codex-cli 0.180.0 instalado pelo npm em `%APPDATA%\npm\codex.ps1`; `codex login status` respondeu "Logged in using ChatGPT" com código 0, sem pedir login. A premissa do login compartilhado com o app de desktop vale.
- [x] T002 [P] Fixtures sintéticas em `tests/fixtures/codex/` (`contracts/codex-app-server.md`): limites do plano pago (5 h e semana), do Free (mês), sem janelas, percentual acima de 100, erro sem login (mensagem medida), `account/read` sem conta, `account/read` com conta e valores-sentinela (`pessoa@example.invalid`, `user_SINTETICO`, `acct_SINTETICO`), conta presente com erro de login vencido ("401 unauthorized", "refresh token"), erro com "429", erro de rede ou servidor, `-32601` (Codex antigo), campo desconhecido, notificações e pedido do servidor intercalados, linha que não é JSON antes da resposta, saída só com lixo
- [x] T003 [P] Recurso `process` do `tokio` e recursos novos do `windows-sys` em `src-tauri/Cargo.toml` (plan.md, Dependências); Codex falso no próprio executável de teste (research.md R11), que responde com uma fixture escolhida por variável de ambiente, demora, sai com erro, fecha sem responder, abre um filho que fica vivo e falha se receber método fora da lista de FR-004

---

## Fase 2: Fundação (bloqueia as histórias)

- [x] T004 `src-tauri/src/provider.rs`: `NoneReason::NotInstalled` e `Outcome::NotInstalled` (sem contar para o intervalo de 5 min e sem apagar a leitura guardada); retrato com o `provider` certo; testes das transições novas, incluindo `stale` aos 15 min e `backoff` respeitado depois de reabrir (data-model.md, `Outcome` e `NoneReason`; FR-008, FR-011; história 2, cenário 1)
- [x] T005 `src-tauri/src/providers.rs`: laço comum, um provedor por vez, regra de 5 min por provedor, volta da suspensão, eventos `provider://changed` por provedor, comando `get_provider_snapshots` (sempre os dois); o Claude passa a usar o laço sem mudar o comportamento (todos os testes da spec 003 continuam passando); registrar no `lib.rs`, no `build.rs` e nas capabilities. Testes: com tentativas lentas, nunca duas leituras ao mesmo tempo nem intervalo menor que 5 min; Codex lento não atrasa o Claude (research.md R9; contracts/provider-snapshot.md; FR-006, FR-007; SC-005)
- [x] T006 [P] Frontend: tipos e estado com vários retratos (`provider.ts`, `App.tsx`, `settings/types.ts`), trocando só o retrato do provedor do evento; testes

---

## Fase 3: História 2 - Entender quando o dado do Codex não é confiável (P1) 🎯 primeiro, pelo princípio II

**Teste independente**: com o Codex falso, cada fixture e cada falha do processo produz o estado e o texto esperados.

- [x] T007 [P] [US2] `src-tauri/src/codex/response.rs`: único lugar que conhece o formato; janelas, nomes por duração, `resetsAt` em ms, plano (data-model.md, `Reading.windows` e `Reading.plan`), acima de 100 vira 100, campos desconhecidos ignorados, mapa de erro para `Outcome` na ordem de research.md R4. Testes com as fixtures, incluindo: a mensagem medida sem login vira `AuthFailed` e nunca `RateLimited`; conta presente com "401" vira `AuthFailed`; "429" vira `RateLimited`; rede e `-32601` viram `Failed` (FR-009, FR-011, FR-012; SC-002)
- [x] T008 [P] [US2] `src-tauri/src/codex/locate.rs`: achar `codex.exe` ou `codex.cmd` no PATH relido do registro a cada tentativa, e o executável nativo da instalação do npm (research.md R2); testes com pastas temporárias e PATH injetado, incluindo "instalado depois de abrir o app"
- [x] T009 [US2] `src-tauri/src/codex/rpc.rs`: abrir o processo escondido com argumentos fixos, num Job Object com `KILL_ON_JOB_CLOSE`, enviar a sequência do contrato com `clientInfo` "AI Notch" e a versão, aceitar como resposta só mensagem com `id`, sem `method` e com `result` ou `error`, ignorar notificações, pedidos do servidor e linhas que não são JSON, `account/read` só depois de erro JSON-RPC, tempo limite de 20 s, saída de erro em `Stdio::null()`, linha acima de 1 MB = ilegível, nada da saída no log nem no texto de erro. Testes com o Codex falso: sucesso, sem login, login vencido, "429", lento, sai com erro, fecha sem responder, só lixo, aviso antes da resposta, método fora da lista nunca enviado, `clientInfo` conferido, e depois do tempo limite nem o processo nem o filho dele existem mais (research.md R3 e R7; FR-001 a FR-006, FR-017)
- [x] T010 [US2] `src-tauri/src/codex/mod.rs`: tentativa do Codex ligada ao laço comum, persistência em `providers/codex.json` e log `codex-tentativas.log` (só horário, tipo, motivo fixo e código). Teste com a fixture de valores-sentinela: nenhum deles aparece no `codex.json`, no log, no payload de `provider://changed` nem em texto de erro (data-model.md, conta do Codex; FR-007, FR-008, FR-010, FR-017; SC-006)
- [x] T011 [P] [US2] Teste estático em `src-tauri/src/codex/`: o código do app não contém `auth.json`, `.codex`, `wham` nem `CredRead` (FR-002)
- [x] T012 [P] [US2] `src/notch/usageText.ts`: textos do Codex de `contracts/provider-snapshot.md`, com testes de cada estado e motivo, incluindo "lendo..." e `backoff` com horário (FR-011, FR-016)

---

## Fase 4: História 1 - Ver o consumo do Codex num segundo anel (P1)

**Teste independente**: com um retrato sintético de 51% no mês, o notch mostra o segundo anel com o símbolo `{ }` e "51%", e o anel do Claude não muda.

- [x] T013 [P] [US1] `src/notch/ProviderGlyph.tsx`: símbolos genéricos (balão para o Claude, chaves para o Codex) com a cor e o tamanho do tema e `aria-hidden`; guarda do princípio VII estendida ao arquivo, com a exceção do desenho registrada (research.md R8)
- [x] T014 [US1] `src/notch/Ring.tsx` e `src/notch/Notch.tsx`: símbolo no centro do anel, Claude como na spec 003 e Codex escondido em `none` e em `error` sem leitura; `aria-label` com o nome do provedor no anel e no "!" ("Login do Codex necessário"); testes, incluindo só o Claude, só o Codex com leitura e os dois (FR-012, FR-013, FR-014; história 1, cenários 1, 2 e 5)

---

## Fase 5: História 3 - Ver Claude e Codex no mesmo card (P2)

- [x] T015 [US3] `src/notch/UsageCard.tsx`: uma seção por provedor, com título `h2`, `aria-labelledby` e o nome do provedor no `aria-label` de cada barra; janelas, rodapé e mensagem de instalação em uma linha; altura medida como antes; testes (FR-015, FR-017; história 3, cenários 1 a 3)
- [x] T016 [US3] Configurações: `SettingsView.providers` em `src-tauri/src/settings_window.rs` e duas linhas em `src/settings/Settings.tsx`, com testes (FR-016; história 3, cenário 4)

---

## Fase 5b: Um card por IA (esclarecimento de 28/12/2026)

- [x] T022 [US3] `src/App.tsx`, `src/notch/Notch.tsx` e `src/notch/UsageCard.tsx`: cada anel marca o provedor (`data-provider`); o card mostra só o provedor do anel sob o mouse e troca sem fechar ao passar para o outro anel; testes em `src/App.test.tsx` e `src/notch/codex.test.tsx` (FR-015; história 3, cenários 1 a 3). Versão 0.4.1

---

## Fase 6: Integração real e polimento

- [x] T017 (manutenção, sem teste próprio) Revisar comentários e `contracts/` com o que foi implementado; registrar decisões novas em research.md
- [x] T018 `/security-review` no diff (processo externo e dados de conta na resposta) e corrigir os achados reais (SC-006)
- [x] T019 Revisão do subagente `qa-engineer` e ajustes
- [x] T020 (manutenção, sem teste próprio) Próxima versão menor (0.4.0) em `package.json`, `src-tauri/Cargo.toml` e lockfiles; `node scripts/check-version.mjs vX.Y.Z`
- [x] T021 PR com o instalador do CI; Rodrigo valida os Cenários A, B, C e E do `quickstart.md` e mede o Cenário D por 3 dias (SC-001, SC-003, SC-004) _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_

---

## Dependências e ordem

- T001 antes de T008 e T009 (confirma o caminho e o login).
- Fase 2 antes das histórias. US2 antes de US1 (princípio II). US3 depois de US1.
- [P] dentro de cada fase podem andar juntas.

## Estratégia

MVP = Fases 1 a 4 (anel do Codex com estados). A Fase 5 completa a leitura no card. A medição de 3 dias (Cenário D) decide se a premissa de login renovado pelo próprio Codex vale; se não valer, volta para a spec.
