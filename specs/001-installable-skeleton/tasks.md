# Tarefas: Esqueleto instalável (walking skeleton)

**Entrada**: documentos de design em `/specs/001-installable-skeleton/`

**Pré-requisitos**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Testes**: incluídos. A constituição (princípio V e gate "uma task não é concluída se deixou um critério de aceitação sem teste") exige teste para cada critério. Critérios que dependem do Windows real (instalador, SmartScreen, bandeja, notificação) são cobertos por passos do [quickstart.md](./quickstart.md), com resultado anotado no PR.

**Organização**: tarefas agrupadas por história de usuário.

## Formato: `[ID] [P?] [História] Descrição`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependência pendente)
- **[História]**: história de usuário da tarefa (US1 a US4 são os códigos das Histórias de Usuário 1 a 4)

## Convenções de Caminho

Projeto Tauri 2 padrão: frontend na raiz (`src/`, `package.json`), backend em `src-tauri/`, tooling em `scripts/`, workflows em `.github/workflows/` (ver plan.md, Project Structure).

---

## Fase 1: Preparação (infraestrutura compartilhada)

**Objetivo**: criar o projeto Tauri 2 e deixá-lo compilando.

- [x] T001 Criar o projeto com `create-tauri-app` (template React + TypeScript, npm) na raiz do repositório, preservando `.claude/`, `.specify/`, `docs/`, `specs/`, `CLAUDE.md`, `README.md` e `LICENSE` (research.md R1)
- [x] T002 Configurar identidade e versão em `src-tauri/tauri.conf.json`: `productName` "AI Notch", `identifier` "com.rodrigoseixas.ainotch", `version` "../package.json", `app.windows` vazio (research.md R2, R9)
- [x] T003 [P] Definir a versão `0.1.0` em `package.json` e em `src-tauri/Cargo.toml` (data-model.md Versão publicada.tag; research.md R9)
- [x] T004 [P] Configurar o bundle só NSIS por usuário em `src-tauri/tauri.conf.json`: `bundle.targets` ["nsis"], `bundle.windows.nsis.installMode` "currentUser", WebView2 por bootstrapper de download (research.md R7)
- [x] T005 [P] Gerar o conjunto de ícones do app em `src-tauri/icons/` com `npm run tauri icon` a partir de uma imagem provisória `app-icon.png`
- [x] T006 Rodar `npm run tauri build` e confirmar que um instalador NSIS é gerado (o ambiente de nuvem é Linux; o instalador é gerado pelo `ci.yml` no Windows e fica como artefato `instalador-nsis` do run)

---

## Fase 2: Fundação (pré-requisitos bloqueantes)

**Objetivo**: CI e estrutura dos módulos que todas as histórias usam.

**⚠️ CRÍTICO**: nenhuma história começa antes desta fase.

- [x] T007 Criar os módulos vazios `src-tauri/src/tray.rs` e `src-tauri/src/update.rs` e registrá-los em `src-tauri/src/lib.rs`
- [x] T008 Criar o workflow `.github/workflows/ci.yml` conforme `contracts/release-pipeline.md` (seção `ci.yml`): `npm ci`, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `node --test scripts/*.test.mjs .claude/hooks/*.test.mjs` e `npm run tauri build -- --config '{"bundle":{"createUpdaterArtifacts":false}}'` sem publicar, em `windows-latest`
- [x] T009 Abrir PR com Fase 1 + T007/T008 e confirmar o `ci.yml` verde antes de seguir

**Ponto de verificação**: projeto compila, CI verde, histórias podem começar.

---

## Fase 3: História de Usuário 1 - Instalar e ver o app rodando (Prioridade: P1) 🎯 MVP

**Meta**: instalador por usuário que abre um ícone na bandeja com a versão no tooltip e a opção "Sair".

**Teste independente**: instalar a partir do instalador gerado localmente (T006) numa conta sem administrador, ver o tooltip "AI Notch v0.1.0" e encerrar por "Sair" (quickstart.md, Cenário B, passos 2, 3 e 6).

### Testes da História de Usuário 1

- [x] T010 [P] [US1] Testes unitários em `src-tauri/src/tray.rs` para o texto do tooltip (`AI Notch v{versão}`) e para os itens fixos do menu (item informativo desabilitado, separador, "Sair"), conforme `contracts/tray-menu.md`

### Implementação da História de Usuário 1

- [x] T011 [US1] Implementar em `src-tauri/src/tray.rs` a criação do ícone da bandeja com tooltip e menu base (item informativo, separador, "Sair"), lendo a versão de `app.package_info().version` (contracts/tray-menu.md; FR-004, FR-005, FR-006)
- [x] T012 [US1] Ligar a bandeja em `src-tauri/src/lib.rs` no `setup` do app e fazer "Sair" encerrar o processo por completo (`app.exit(0)`) (FR-006)
- [x] T013 [US1] Escrever no `README.md` a seção de instalação em português: link fixo `https://github.com/rodrigo-seixas/ai-notch/releases/latest/download/AI-Notch-Setup.exe`, por que o SmartScreen avisa e como prosseguir ("Mais informações" → "Executar assim mesmo"), e como fixar o ícone na bandeja (FR-016, FR-019)
- [x] T014 [US1] Validar no Windows os passos 1 a 3 e 5 a 9 do Cenário B e o passo 5 do Cenário D do quickstart.md com o instalador local, e anotar os resultados no PR (história 1, cenários 1 a 6; FR-003; FR-004)

**Ponto de verificação**: app instala, aparece na bandeja com a versão e encerra.

---

## Fase 4: História de Usuário 2 - Receber uma versão nova sem reinstalar (Prioridade: P1)

**Meta**: o app detecta versão nova, avisa e, com um clique, atualiza e reabre.

**Teste independente**: com a v0.1.0 instalada e a v0.1.1 publicada, abrir o app, clicar em "Atualizar para v0.1.1" e ver "AI Notch v0.1.1" (quickstart.md, Cenário C). A validação de ponta a ponta depende da US3 (publicação); a lógica é testada antes com testes unitários.

### Testes da História de Usuário 2

- [x] T015 [P] [US2] Testes unitários da máquina de estados em `src-tauri/src/update.rs` cobrindo todas as transições de data-model.md (Estado da atualização): `Idle`→`Checking`→`Idle` sem versão maior; `Checking`→`Available(v)`; falha em `Checking` por rede, HTTP 404, `latest.json` malformado ou timeout volta a `Idle` sem notificar; `Available`→`Downloading`→`Installing`; falha de download, de assinatura ou timeout leva a `Failed(v, motivo)` sem trocar a versão instalada; clique em `Failed` vai direto a `Downloading`; verificação periódica em `Available`/`Failed` não esconde o item nem notifica de novo, a menos que surja versão maior; nenhuma verificação em paralelo nem durante `Downloading`/`Installing`
- [x] T016 [P] [US2] Testes unitários em `src-tauri/src/update.rs` garantindo que versões iguais ou menores que a instalada nunca levam a `Available` (FR-013), testando a mesma função de comparação que T021 passa ao plugin como `version_comparator`
- [x] T016a [P] [US2] Testes unitários do agendamento em `src-tauri/src/update.rs` com relógio falso injetável: nova verificação 6 h após sucesso e 15 min após falha; timeouts de 30 s (verificação) e 10 min (download) aplicados (data-model.md, Agendamento; FR-008, FR-013a; história 2, cenário 3; SC-004)
- [x] T017 [P] [US2] Testes unitários em `src-tauri/src/tray.rs` para o item dinâmico de atualização por estado ("Atualizar para v{nova}" habilitado em `Available`/`Failed`, "Atualizando para v{nova}…" desabilitado em `Downloading`/`Installing`, ausente em `Idle`/`Checking`) e para os textos das notificações (contracts/tray-menu.md)

### Implementação da História de Usuário 2

- [x] T018 [US2] Adicionar os plugins `tauri-plugin-updater` e `tauri-plugin-notification` (Rust e npm) e as permissões em `src-tauri/capabilities/default.json` (research.md R5, R6). _Ajuste: só a parte Rust; como o frontend não chama os plugins, os pacotes npm e as permissões não são necessários (princípio IV, leveza)._
- [x] T019 [US2] Configurar o updater em `src-tauri/tauri.conf.json`: `bundle.createUpdaterArtifacts` true, `plugins.updater.endpoints` com a URL de contracts/update-manifest.md, `plugins.updater.windows.installMode` "passive" e `plugins.updater.pubkey` com a chave pública (data-model.md Chave de assinatura de atualizações.Pública; quickstart.md, Pré-requisitos 2 a 4)
- [x] T020 [US2] Implementar em `src-tauri/src/update.rs` a máquina de estados de data-model.md (Estado da atualização) separada da chamada ao plugin, para que T015 e T016 rodem sem rede
- [x] T021 [US2] Implementar em `src-tauri/src/update.rs` o laço de verificação com intervalos e timeouts injetáveis (ao abrir; 6 h após sucesso; 15 min após falha), chamando o updater com `version_comparator` e `timeout` configurados e alimentando a máquina de estados (FR-008, FR-013, FR-013a)
- [x] T022 [US2] Ao entrar em `Available(v)`, disparar a notificação "AI Notch v{nova} disponível" uma única vez e atualizar o menu da bandeja (FR-009; contracts/tray-menu.md)
- [x] T023 [US2] Ao clicar em "Atualizar para v{nova}", executar `download_and_install` (no Windows o app encerra e o instalador o reabre; sem `app.restart()`); em falha, ir para `Failed`, notificar "Não foi possível atualizar para v{nova}" e manter o item para tentar de novo (FR-010, FR-011, FR-012)
- [x] T024 [US2] _(Cenário C feito; Cenário D, passos 1 a 4, registrado como lacuna em spec.md)_ Validar no Windows o Cenário C e os passos 1 a 4 do Cenário D do quickstart.md (incluindo a assinatura adulterada com servidor local) depois da US3, e anotar os resultados e tempos no PR (história 2, cenários 1, 2, 4 e 5; FR-011; SC-004, SC-005, SC-007)

**Ponto de verificação**: o app instalado atualiza sozinho com um clique.

---

## Fase 5: História de Usuário 3 - Publicar uma versão a partir de uma tag (Prioridade: P2)

**Meta**: tag `vX.Y.Z` gera e publica o release com instalador e `latest.json`, sem passos manuais.

**Teste independente**: criar a tag `v0.1.0` e ver o release publicado com os arquivos e o link fixo do README funcionando (quickstart.md, Cenário A).

### Testes da História de Usuário 3

- [x] T025 [P] [US3] Testes em `scripts/check-version.test.mjs` (node --test) para o `check-version.mjs`: tag igual às três versões passa; `tauri.conf.json` com `"version": "../package.json"` é resolvido para a versão do `package.json`; tag sem `v`, tag não SemVer, ou qualquer arquivo com versão diferente falha com mensagem em português citando arquivo e versão (contracts/release-pipeline.md; data-model.md Versão publicada.tag)

### Implementação da História de Usuário 3

- [x] T026 [US3] Implementar `scripts/check-version.mjs` conforme contracts/release-pipeline.md (seção `scripts/check-version.mjs`), lendo `package.json`, `src-tauri/Cargo.toml` e `src-tauri/tauri.conf.json`, resolvendo a referência `../package.json` (FR-017)
- [x] T027 [US3] Gerar o par de chaves do updater e cadastrar os segredos `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` no repositório (tarefa do Rodrigo, guiada pelo quickstart.md, Pré-requisitos 2 e 3; data-model.md Chave de assinatura de atualizações.Privada + senha; FR-018)
- [x] T028 [US3] Criar `.github/workflows/release.yml` conforme contracts/release-pipeline.md (seção `release.yml`): gatilho em tags `v*.*.*`, checagem de versão, falha se a chave estiver vazia sem imprimir o valor, `tauri-apps/tauri-action@v1` com `releaseDraft: true`, `uploadUpdaterJson: true`, `updaterJsonPreferNsis: true` (data-model.md Versão publicada.name, Versão publicada.draft; FR-014, FR-015)
- [x] T029 [US3] Adicionar ao `release.yml` o passo que publica a cópia `AI-Notch-Setup.exe` no rascunho com `gh release upload --clobber` e, por último, `gh release edit <tag> --draft=false` (data-model.md Versão publicada.assets, Versão publicada.draft; FR-015, FR-016; research.md R8)
- [x] T030 [US3] Executar o Cenário A do quickstart.md: publicar `v0.1.0` no repositório real e os dois testes negativos (tag divergente e chave ausente) **num fork**; anotar no PR o tempo da tag ao release (história 3, cenários 1 a 4; SC-003)

> **Ajuste de ordem (24/12/2026):** a tag `v0.1.0` (T030) só será criada depois de T018 e T019 da história 2. Se a v0.1.0 sair sem o updater e a chave pública, quem instalá-la nunca vai receber a v0.1.1, e o Cenário C do quickstart não teria como ser validado. Os workflows e o script (T025 a T029) já ficam prontos e mergeados antes disso.

**Ponto de verificação**: versões são publicadas só com uma tag.

---

## Fase 6: História de Usuário 4 - Uma única instância (Prioridade: P3)

**Meta**: abrir o atalho de novo não duplica o app.

**Teste independente**: com o app aberto, abrir o atalho de novo e conferir um único ícone e um único processo (quickstart.md, Cenário B, passo 4).

### Testes da História de Usuário 4

- [x] T031 [US4] Validar no Windows os passos 4 e 7 do Cenário B do quickstart.md e anotar no PR (o comportamento é do plugin oficial; não há lógica própria para teste unitário)

### Implementação da História de Usuário 4

- [x] T032 [US4] Registrar `tauri-plugin-single-instance` como o primeiro plugin do builder em `src-tauri/src/lib.rs`, com callback sem efeito visível (research.md R3; FR-007)

**Ponto de verificação**: todas as histórias funcionam.

---

## Fase 7: Acabamento e itens transversais

- [x] T033 [P] Atualizar `CLAUDE.md` com os comandos reais de build, lint e teste do projeto
- [x] T034 [P] Medir e registrar no PR o tamanho do instalador (SC-002) e a memória parado na bandeja (SC-006)
- [x] T035 _(Cenários A a C feitos; lacunas do D em spec.md)_ Executar o ciclo completo do quickstart.md (Cenários A a D) com `v0.1.0` → `v0.1.1` e anotar no PR (SC-008)
- [x] T036 Pedir revisão do subagente `qa-engineer` sobre o diff e os resultados do quickstart antes do merge final
- [x] T037 Atualizar o status da spec para entregue em `specs/001-installable-skeleton/spec.md` e registrar as métricas do princípio VI

---

## Dependências e Ordem de Execução

### Fase Dependencies

- **Preparação (Fase 1)**: sem dependências.
- **Fundação (Fase 2)**: depende da Preparação; bloqueia todas as histórias.
- **US1 (Fase 3)**: depende da Fase 2.
- **US2 (Fase 4)**: implementação depende da US1 (o menu da bandeja). A validação de ponta a ponta (T024) depende da US3 publicada.
- **US3 (Fase 5)**: depende da Fase 2; T027 (segredos) precisa estar feito antes de T028 rodar de verdade. Pode ser feita em paralelo à US2.
- **US4 (Fase 6)**: depende só da Fase 2.
- **Acabamento (Fase 7)**: depende de todas as histórias.

### Ordem recomendada para uma pessoa só

Fase 1 → Fase 2 → US1 → US4 → US3 (workflows prontos) → US2 (updater) → T030 publica `v0.1.0` → `v0.1.1` para validar a atualização → Acabamento.

### Dentro de cada história

- Testes primeiro, falhando, depois a implementação.
- Máquina de estados (T020) antes do laço de verificação e da interface (T021 a T023).

### Oportunidades de paralelismo

- T003, T004, T005 em paralelo.
- T010, T015, T016, T016a, T017, T025 em paralelo (arquivos de teste diferentes).
- US3 e US4 em paralelo à US2.

---

## Exemplo de paralelismo: História de Usuário 2

```text
# Testes da US2 juntos:
T015 máquina de estados em src-tauri/src/update.rs
T016 regra de versão em src-tauri/src/update.rs (mesmo arquivo de T015: executar em sequência se o mesmo agente editar)
T017 itens dinâmicos e notificações em src-tauri/src/tray.rs
```

---

## Estratégia de Implementação

### MVP primeiro

1. Fases 1 e 2.
2. US1: instalador local que abre na bandeja.
3. **Parar e validar** o Cenário B do quickstart.

### Entrega incremental

1. US1 → instalável local.
2. US4 → sem duplicação.
3. US3 → primeira versão pública `v0.1.0`.
4. US2 → `v0.1.1` chega sozinha ao app instalado. Aqui a feature está entregue (SC-008).

---

## Notas

- Tarefas sem critério direto da spec têm outra origem: T005 e T008 são infraestrutura do plan; T033, T036 e T037 são gates da constituição (princípios V e VI).
- O dono `rodrigo-seixas` nas URLs foi conferido contra o remoto do repositório em 24/12/2026 (a URL do updater fica embutida no binário).
- T027 é a única tarefa que exige ação do Rodrigo fora do código (gerar e guardar a chave, cadastrar segredos).
- Cada critério de aceitação da spec está coberto por um teste unitário (T010, T015, T016, T016a, T017, T025) ou por um passo do quickstart anotado no PR (T014, T024, T030, T031, T035).
- Commit por tarefa ou por grupo lógico; PRs pequenos por fase.
