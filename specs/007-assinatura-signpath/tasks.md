# Tarefas: Instalador assinado pela SignPath

**Entrada**: documentos de design em `specs/007-assinatura-signpath/`
**Pré-requisitos**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Testes**: pedidos pela constituição (princípio II e regra "uma task só está concluída quando o critério de aceitação dela tem teste passando").

**Formato**: `[ID] [P?] [História] Descrição`. `[P]` = pode rodar em paralelo.

## Fase 1: Preparação

Nada a preparar: a entrega 1 não tem dependência nova.

---

## Fase 2: Histórias 1 e 2 - Pronto para a adesão e atualização desligável (P1) 🎯 PR 1, v0.9.0

**Teste independente**: Cenário A do [quickstart](./quickstart.md) e a tabela de research.md R5 com os itens da entrega 1 marcados.

- [x] T001 [P] [US1] `PRIVACY.md` (novo) conforme FR-003: o que sai do computador (login de cada IA só ao endereço oficial dela, para ler o consumo; busca de atualizações no GitHub, desligável), o que nunca sai (token, chave, e-mail em log, erro ou tela), nada de análise de uso; link para a opção nas Configurações; início com o Windows ligado na primeira execução e como desligar; WebView2 baixado da Microsoft quando faltar; o app só lê o login das ferramentas de IA, nunca escreve nem contorna a segurança delas
- [x] T002 [P] [US1] README: seção "Política de assinatura de código" (FR-001) com a frase em português e a original em inglês da SignPath, papéis autor/revisor/aprovador (Rodrigo nos três, com link para o perfil), link para `PRIVACY.md`; trocar "Por que o SmartScreen avisa" pelo estado real e honesto (FR-011); atualizar a seção "Status" e "Atualizações" (opção de desligar)
- [x] T003 [P] [US1] `scripts/release-notes.mjs` (novo) com o texto da release (FR-002, contracts/release-assinado.md) e `scripts/release-notes.test.mjs`: o texto tem a descrição do app, a instrução de instalação e os links para a política de assinatura e para `PRIVACY.md`; incluído em `npm run test:node`
- [x] T004 [US1] `.github/workflows/release.yml`: `releaseBody` vindo de `scripts/release-notes.mjs` (saída num passo anterior), sem mudar mais nada do fluxo
- [x] T005 [P] [US1] Tela do instalador (FR-004, research.md R4): `src-tauri/windows/instalador-aviso.txt` (novo) com o resumo da privacidade e a licença MIT, ligado em `bundle.licenseFile` no `src-tauri/tauri.conf.json`, com os avisos de início com o Windows e do WebView2; teste em `scripts/` (node) que confere que o arquivo existe, está numa codificação que o NSIS mostra sem quebrar acentos, traz a URL completa de `PRIVACY.md` no GitHub e os dois avisos
- [x] T006 [US2] `autoUpdate` em `src-tauri/src/preferences.rs` → [data-model.md](./data-model.md#preferências-preferencesjson) Preferências.autoUpdate; testes: ausente vale ligado (arquivo da 0.8.1 sem o campo), valor não booleano vira ausente sem zerar o resto, `false` vai e volta igual
- [x] T007 [US2] `src-tauri/src/update.rs`: antes de cada consulta, o laço lê a preferência; desligada, não chama a rede e só espera o próximo intervalo (research.md R6); ligar pede uma verificação na hora. Ligar acorda o laço por um `Notify` (research.md R6). Testes na parte pura: com a opção desligada, nenhuma consulta na primeira volta (ao abrir) nem em vários ciclos; ao ligar, uma consulta imediata e nunca duas ao mesmo tempo; desligar com versão já avisada mantém o "Atualizar para…"
- [x] T008 [US2] Comando `set_auto_update` e `autoUpdate` na view em `src-tauri/src/settings_window.rs` ([contracts/preferencia-atualizacao.md](./contracts/preferencia-atualizacao.md)), permissão em `build.rs` e `capabilities/settings.json`; testes da view e da gravação
- [x] T009 [US2] Caixa "Procurar atualizações automaticamente" com o texto de ajuda em `src/settings/Settings.tsx`, `types.ts` e `main.tsx`; teste em `src/settings/Settings.test.tsx`: ligada por padrão, desmarcar chama `setAutoUpdate(false)`, rótulo associado e uso pelo teclado
- [x] T010 Subir a versão para 0.9.0 e rodar todas as checagens (`cargo fmt --check`, `clippy`, `cargo test`, `npm test`, `tsc`, `npm run build`, `npm run test:node`, `check-version v0.9.0`); conferir no artefato do CI que a tela do instalador aparece (R4). *A tela, os acentos e a primeira linha sem caractere estranho ficam para o Cenário A (T011), no instalador do CI.*
- [x] T011 Validação do Rodrigo no Windows: Cenário A, inclusive a desinstalação (FR-012). *Validado pelo Rodrigo em 28/12/2026.*

**Checkpoint**: projeto pronto para o pedido de adesão; o Rodrigo pode pedir à SignPath.

---

## Fase 3: História 3 - Cada versão assinada (P2) 🔒 PR 2, depois da adesão aceita

*Em espera (28/12/2026): o pedido à SignPath fica para depois do lançamento, porque o formulário exige reputação (docs/assinatura-instalador.md).*

**Teste independente**: Cenário B do [quickstart](./quickstart.md).

- [ ] T012 [P] [US3] `scripts/latest-json.mjs` (novo) e teste com fixture de um `latest.json` real de versão anterior (research.md R3): igualdade estrutural (todas as chaves de `platforms`), `signature` igual ao conteúdo do `.sig`, URL com o nome como o GitHub publica (caso de teste com espaço no nome virando ponto)
- [ ] T013 [US3] Caminho assinado no `.github/workflows/release.yml` atrás de `vars.SIGNPATH_ENABLED` ([contracts/release-assinado.md](./contracts/release-assinado.md)): build pela CLI, `upload-artifact` com `archive: false`, ação da SignPath com espera de 3600 s, `tauri signer sign` sobre o instalador assinado, `latest-json.mjs`, release em rascunho e só no fim público. Sem a variável, o caminho de hoje fica idêntico (FR-009, conferido comparando os passos). Chave e senha do updater só por variável de ambiente; nenhum segredo impresso (FR-013), com um teste node que acusa `secrets.` usado fora de `env:` no `release.yml`. Depois de publicar, baixar o instalador e conferir o `.sig` com a chave pública. Confirmar se `upload-artifact` aceita `archive: false` e o input `skip-decompress` da ação
- [ ] T014 [US3] `.signpath/` com a configuração do artefato (instalador `.exe` na raiz, metadados "AI Notch" e versão) ligada ao FR-010
- [ ] T015 [US3] Publicar uma versão de teste com a assinatura ligada; o Rodrigo aprova; conferir a assinatura, os metadados, o auto-update de uma versão anterior e um pedido recusado ou expirado que deixa o release em rascunho (Cenário B)

---

## Fase final: Acabamento

- [ ] T016 Atualizar `docs/assinatura-instalador.md` com o estado (adesão pedida, aceita ou recusada) e, se recusada, abrir a decisão do plano B

## Dependências

- T004 depende de T003. T007 depende de T006. T008 depende de T006 e T007. T009 depende de T008.
- A Fase 3 depende da adesão aceita pela SignPath (passo do Rodrigo) e da Fase 2 publicada.
- Em paralelo: T001, T002, T003 e T005.
