# Tarefas: Consumo do Claude no notch

**Entrada**: documentos de design em `/specs/003-provedor-claude/`

**Pré-requisitos**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md, pesquisa-provedor.md

**Testes**: incluídos. A constituição exige teste para cada critério de aceitação e, pelo princípio II, todo estado de erro é testado com fixtures antes do teste com a conta real. O que depende do Windows e da conta real fica no [quickstart.md](./quickstart.md), com o resultado anotado no PR.

**Organização**: tarefas agrupadas por história de usuário. Fixtures em `tests/fixtures/claude/`, sempre sintéticas e com nomes diferentes dos arquivos reais.

## Formato: `[ID] [P?] [História] Descrição`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependência pendente)
- **[História]**: US1 a US4 são as Histórias de Usuário 1 a 4 da spec

## Convenções de Caminho

Frontend em `src/` (notch em `src/notch/`, Configurações em `src/settings/`), backend em `src-tauri/src/` (provedor em `src-tauri/src/provider.rs` e `src-tauri/src/claude/`), fixtures em `tests/fixtures/claude/`.

---

## Fase 1: Preparação

**Objetivo**: dependências e fixtures.

- [x] T001 Adicionar `reqwest` 0.13 (sem recursos padrão, com `rustls` e `json`, mesma versão já presente) e `time` 0.3 (`parsing`, `formatting`, `macros`) em `src-tauri/Cargo.toml`; justificar no PR que não aumentam o binário (plan.md, Contexto Técnico)
- [x] T002 [P] Criar as fixtures de `pesquisa-provedor.md` em `tests/fixtures/claude/`: `credentials.sample.json`, `credentials-expirado.sample.json`, `credentials-sem-oauth.sample.json`, `credentials-nao-json.sample.txt`, `credentials-emissor-estranho.sample.json`, `usage-ok.json`, `usage-com-modelos.json`, `usage-sem-nada.json`, `usage-reset-nulo.json`, `usage-campo-desconhecido.json`, `usage-nao-json.txt` (todas sintéticas; tokens com o texto `FIXTURE`)

---

## Fase 2: Fundação (bloqueia as histórias)

**Objetivo**: estados, máquina e retrato do provedor, sem rede.

- [x] T003 Criar `src-tauri/src/provider.rs` com `ProviderStatus`, `NoneReason`, `Reading`, `UsageWindow`, `Outcome` e `ProviderSnapshot` (serializado como em `contracts/provider-snapshot.md`), conforme data-model.md
- [x] T004 Implementar em `src-tauri/src/provider.rs` a `ProviderMachine` pura com relógio injetado (`should_attempt`, `finish`, `snapshot(now)`), seguindo a tabela de transições de data-model.md, e os testes de cada transição: `ok`, `stale` por idade (15 min) e por falha com leitura, `needsAuth`, `backoff` com `retry_at = max(Retry-After, 5 min)` e 15 min sem `Retry-After`, `error` sem leitura, `none` nos dois motivos, e nunca tentar antes de 5 min (FR-005, FR-006, FR-009, FR-010)
- [x] T005 Persistência em `src-tauri/src/provider.rs`: carregar e gravar `providers/claude.json` (gravação atômica; arquivo ilegível ignorado), com teste de ida e volta, de que `retry_at` e `last_attempt` sobrevivem a reabrir (FR-006, FR-008) e de que o JSON gravado não tem campo de token nem de e-mail

**Ponto de verificação**: máquina e persistência testadas sem rede.

---

## Fase 3: História 3 - Entender quando o dado não é confiável (P1) 🎯 primeiro, pelo princípio II

**Objetivo**: ler o login e o consumo com todos os erros cobertos, antes de qualquer interface.

**Teste independente**: com cada fixture e cada resposta HTTP simulada, o resultado (`Outcome`) e o estado batem com `contracts/claude-usage.md`.

- [x] T006 [P] [US3] `src-tauri/src/claude/credentials.rs`: localizar o arquivo (`CLAUDE_CONFIG_DIR` ou pasta do usuário), ler só com `std::fs::read`, validar prefixo `sk-ant-oat` e validade com 60 s de folga, extrair o plano; tipo do token sem `Debug`, `Display` nem `Serialize`; testes com as fixtures de credencial para `Ok`, `Missing`, `Expired`, `WrongIssuer`, `Unreadable` (FR-001, FR-002, FR-003, FR-016)
- [x] T007 [P] [US3] `src-tauri/src/claude/response.rs`: único lugar que conhece o formato da resposta; desserializar janelas opcionais, ignorar desconhecidos, nomes em português (research.md R9), ordenar, descartar janelas sem `utilization`, `resets_at` em ms ou nulo; testes com as fixtures `usage-*` (FR-007, FR-009, casos de borda de formato e percentual fora de 0–100)
- [x] T008 [US3] `src-tauri/src/claude/client.rs`: requisição com host fixo, sem redirecionamento, tempo limite de 15 s e os cabeçalhos do contrato; mapear 200/401/403/429/3xx/5xx/tempo esgotado/rede para `Outcome`; `Retry-After` em segundos e em HTTP-date; nunca registrar corpo de resposta nem cabeçalhos de requisição; testes com servidor HTTP falso local (`std::net::TcpListener`, só nos testes) para cada código e para tempo esgotado (FR-004, FR-006, FR-016)
- [x] T009 [US3] `src-tauri/src/claude/mod.rs`: laço de leitura (ao abrir e a cada 5 min, fatias de 30 s para acordar da suspensão, research.md R4); `NoLogin` sem acesso à rede; token expirado ou de outro emissor nunca enviado; emitir `provider://changed` para `notch` e `settings` a cada mudança; comando `get_provider_snapshot`; registrar em `src-tauri/src/lib.rs`, no `build.rs` (manifesto) e nas capabilities das duas janelas; log local de tentativas só com horário e resultado (SC-005)
- [x] T010 [P] [US3] `src/notch/usageText.ts` (+ `usageText.test.ts`): textos de estado, idade e reinício de `contracts/provider-snapshot.md`, com testes de cada estado, de reinício passado, nulo e acima de 24 h, e de idade (`agora`, minutos, horas)

**Ponto de verificação**: todos os estados e respostas exigidos pela constituição com teste passando (SC-002).

---

## Fase 4: História 1 - Ver o consumo do Claude no anel (P1)

**Objetivo**: anel com percentual e faixa de cor.

**Teste independente**: com um retrato de 37%, o notch mostra o anel um pouco acima de um terço e o texto "37%".

- [x] T011 [P] [US1] Tema: seção opcional `usage` em `src-tauri/src/theme.rs` e `src-tauri/src/themes/padrao.json` conforme `contracts/theme-usage.md` (validação, padrão quando ausente, contraste 3:1 das faixas e 4,5:1 do card) e fixtures `tests/fixtures/themes/usage-*.json`; testes de tema sem a seção (compatível com a spec 002), com valor inválido e com contraste baixo (FR-012)
- [x] T012 [P] [US1] _(os limites chegam em `theme.usage`, sem campo `thresholds` à parte)_ Variáveis CSS do anel e do card em `src/notch/themeToCss.ts` (+ teste); guarda do princípio VII estendida aos arquivos novos
- [x] T013 [US1] `src/notch/Ring.tsx` (+ `Ring.test.tsx`): anel SVG com o percentual limitado a 0–100, texto sempre visível com o valor informado, faixa por `thresholds` (69 normal, 70 atenção, 90 crítico), esmaecido em `stale` e `backoff`; `aria-label` com o percentual e o estado (FR-010, FR-011, FR-012; história 1, cenários 1 e 2)
- [x] T014 [US1] `src/notch/Notch.tsx` e `src/App.tsx`: ouvir `provider://changed`, pedir `get_provider_snapshot` ao abrir e mostrar anel, "Sem dados", "Claude não conectado", "Sem medição" ou alerta conforme o estado; teste de cada estado no `Notch.test.tsx` (FR-009, FR-010)

---

## Fase 5: História 2 - Ver os detalhes ao passar o mouse (P1)

**Objetivo**: card com as janelas e o reinício.

**Teste independente**: com um retrato de duas janelas, passar o mouse mostra as duas linhas com percentual e horário.

- [x] T015 [P] [US2] `src-tauri/src/placement.rs`: função pura que decide o lado e o deslocamento do card (abaixo, acima, deslocado para dentro da área útil) a partir da pílula, do tamanho do card e da área útil do monitor, com testes nas quatro bordas e nos cantos (FR-015; história 2, cenário 4)
- [x] T016 [US2] `src-tauri/src/notch_window.rs`: comando `set_card_open` que amplia ou encolhe a janela mantendo a pílula no mesmo lugar da tela, sem mexer na posição salva; o `settle` e o redimensionar ignoram a área do card; `NotchState.card` (contracts/provider-snapshot.md; research.md R5)
- [x] T017 [US2] `src/notch/UsageCard.tsx` (+ `UsageCard.test.tsx`): uma linha por janela com nome, percentual em texto, barra e reinício; rodapé com idade, plano e mensagem do estado; nunca mostra e-mail ou token; aparência só por variáveis CSS (FR-013, FR-014, FR-016; história 2, cenários 1, 2, 5 e 6)
- [x] T018 [US2] Abrir e fechar o card em `src/App.tsx`: abrir 150 ms depois de o mouse parar na pílula, fechar ao sair da janela, não abrir durante arraste ou redimensionar; testes do temporizador e do fechamento (história 2, cenário 3; SC-003)
- [x] T019 [US2] Linha de estado do Claude na tela de Configurações: `SettingsView.claude` em `src-tauri/src/settings_window.rs` e exibição em `src/settings/Settings.tsx`, com testes (FR-017)

---

## Fase 6: História 4 - Instalar sem clique desnecessário (P3)

- [x] T020 [P] [US4] `src-tauri/windows/hooks.nsh` com `NSIS_HOOK_POSTINSTALL` → `SetAutoClose true` e `bundle.windows.nsis.installerHooks` em `src-tauri/tauri.conf.json` (research.md R8); validar pelo Cenário D do quickstart (FR-018)

---

## Fase 7: Integração real e polimento

- [x] T021 Revisar comentários e `contracts/` com o que foi implementado; registrar decisões novas em research.md
- [x] T022 `/security-review` sobre o diff (credenciais) e aplicar o que for real (SC-006)
- [x] T023 Revisão do subagente `qa-engineer` sobre o diff e a cobertura dos critérios
- [x] T024 Abrir o PR com o instalador e pedir ao Rodrigo os Cenários A a E do quickstart, com a conta real (SC-001, SC-003, SC-004) _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_
- [x] T025 Subir a versão para `0.3.0` em `package.json`, `src-tauri/Cargo.toml` e lockfiles no mesmo PR; depois do merge, o Rodrigo publica pelo Run workflow

---

## Dependências

- Fase 1 → Fase 2 → Fase 3 (US3) → Fases 4 (US1) e 5 (US2). A US4 (T020) é independente e pode ir a qualquer momento.
- T006 e T007 em paralelo; T008 depende de T007; T009 depende de T004, T005, T006 e T008.
- T013 depende de T011 e T012; T016 depende de T015; T017 depende de T010.

## Exemplos de paralelismo

- Fase 3: T006, T007 e T010 juntas.
- Fase 4: T011 e T012 juntas.
- Fase 5: T015 e T017 juntas; T020 a qualquer momento.

## Estratégia de implementação

1. Fundação e estados primeiro (Fases 2 e 3): é o que o princípio II exige e o que mais pode dar errado.
2. Anel (Fase 4) e card (Fase 5) em cima do retrato já testado.
3. Tudo num único PR, como o Rodrigo pediu, com o instalador do CI para o teste com a conta real.

## Ajustes do teste no Windows (27/12/2026)

- [x] T026 Card abre sem quadro fantasma: janela só cresce para baixo e card limitado à largura da janela fechada em `src-tauri/src/placement.rs`, `src-tauri/src/notch_window.rs` e `src/notch/themeToCss.ts` (research.md R11)
- [x] T027 Nível de memória do WebView2 renovado ao fechar o card em `src-tauri/src/notch_window.rs` (research.md R11)
- [x] T028 Rodrigo: Cenário C do `quickstart.md` (dado antigo, sem rede por mais de 15 min), pendente para 27/12 _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_
- [x] T029 Rodrigo: medir a memória com o card fechado, aberto e 30 s depois de fechar _(02/01/2027, 1.0.1 com as 5 IAs, medido pelo Rodrigo: 8 a 13 MB em repouso; 42 a 56 MB durante as leituras; 55 MB logo depois de ligar a 5ª IA; cerca de 30 MB com o card aberto e depois de fechar. Em repouso, dentro do limite de 50 MB do SC-001.)_

## v0.3.1: login vencido mostra o último dado (27/12/2026)

- [x] T030 Retrato em `needsAuth` com a última leitura e campo `expired` por janela e no anel em `src-tauri/src/provider.rs` (research.md R12)
- [x] T031 Anel com "!" e "—" depois do reinício, card esmaecido com "Lido há X h. Abra o Claude Code para atualizar." e linha nas Configurações em `src/notch/` (contracts/provider-snapshot.md)
- [x] T032 Testes do retrato (Rust) e do anel, do card e dos textos (Vitest)
- [x] T033 Versão 0.3.1
- [x] T034 Rodrigo: com o login vencido, conferir o último percentual esmaecido com "!", o card com "Lido há X h" e o "—" depois do reinício da janela de 5 h _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_
