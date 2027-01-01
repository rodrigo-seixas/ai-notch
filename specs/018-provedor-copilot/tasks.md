# Tasks: Consumo do Copilot no notch

## Fase 1: Fundação

- [x] T001 Mensagens com cabeçalho `Content-Length` em `src-tauri/src/cli_rpc.rs`, com teste de tamanho, cabeçalho inválido e saída que fecha no meio
- [x] T002 [P] Fixtures sintéticas em `tests/fixtures/copilot/` a partir da sonda do Rodrigo, com `LEIA-ME.md`

## Fase 2: História 1 (P1), ver o consumo do mês

- [x] T003 [US1] `src-tauri/src/copilot/locate.rs`: `copilot.exe` ou `copilot.cmd` no PATH, nunca `.ps1`, argumentos fixos
- [x] T004 [US1] `src-tauri/src/copilot/rpc.rs`: só `account.getQuota`, com Copilot falso nos testes
- [x] T005 [US1] `src-tauri/src/copilot/response.rs`: janelas premium, chat e sugestões; reinício não informado no Free
- [x] T006 [US1] Anel de fora com as sugestões quando o chat está no anel (`Reading::outer_window` em `src-tauri/src/provider.rs`)
- [x] T007 [US1] Copilot na ordem dos provedores e na lista do notch (`providers.rs`, `preferences.rs`, `src/notch/provider.ts`, `src/notch/Notch.tsx`)
- [x] T008 [US1] Card: "reinicia no mês que vem" sem data (`src/notch/usageText.ts`, `src/notch/UsageCard.tsx`)

## Fase 3: História 2 (P1), dado não confiável

- [x] T009 [US2] Erros classificados (sem login, limite, método inexistente) e os seis estados de ponta a ponta em `src-tauri/src/copilot/mod.rs`
- [x] T010 [US2] Textos de login, não instalado e sem medição em `src/notch/usageText.ts`, com `src/notch/copilot.test.tsx`

## Fase 4: História 3 (P2), Configurações

- [x] T011 [US3] Linha do Copilot em Provedores (vem da lista do notch, sem código novo), com teste da linha de estado

## Fase 5: Acabamento

- [x] T012 PRIVACY.md, aviso do instalador e README com o Grok e o Copilot
- [x] T013 Versão 0.17.0
- [x] T014 Revisão do qa-engineer (ajustes aplicados) e `/security-review` (nenhuma vulnerabilidade de alta confiança)
- [x] T015 Validação do Rodrigo no Windows (SC-001), 01/01/2027

## Fase 6: Ajustes pedidos pelo Rodrigo (01/01/2027, 19:53)

- [x] T016 FR-011: 4 IAs sem "+N" (`MAX_PARTS` em `src-tauri/src/placement.rs`, `MAX_SHOWN` em `src/notch/parts.ts`, larguras em `src-tauri/src/theme.rs`), com `tests/fixtures/shape-parts-cases.json` e os testes do notch atualizados; conferido em captura das 6 formas
- [x] T017 FR-012: `DEFAULT_SCALE` 1,15 e migração para a versão 3 em `src-tauri/src/preferences.rs`; passos em centésimos em `placement::step_scale`; "Tamanho padrão" em `settings_window.rs`
- [x] T018 Revisão do qa-engineer dos ajustes
- [x] T019 Validação do Rodrigo no Windows: 4 IAs visíveis e notch 15% maior, 01/01/2027
