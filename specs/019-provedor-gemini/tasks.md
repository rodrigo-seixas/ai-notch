# Tarefas: Consumo do Gemini no notch

**Entrada**: [spec.md](./spec.md), [plan.md](./plan.md), [contracts/agy-usage.md](./contracts/agy-usage.md)

## Fase 1: Fundação

- [x] T001 `cli_rpc::run_to_end` em `src-tauri/src/cli_rpc.rs`: processo escondido, sem entrada, saídas limitadas, tempo limite
- [x] T002 [P] Fixtures sintéticas em `tests/fixtures/gemini/` a partir da sonda do Rodrigo, com `LEIA-ME.md`

## Fase 2: História 1 (P1), ver o consumo

- [x] T003 [US1] `src-tauri/src/gemini/locate.rs`: `agy` no PATH, no atalho do winget e na pasta do instalador; argumentos fixos
- [x] T004 [US1] `src-tauri/src/gemini/response.rs`: baldes `gemini-*`, 5 horas no anel e semana fora, reinício em 1970 sem data
- [x] T005 [US1] Gemini na ordem dos provedores e na lista do notch (`providers.rs`, `preferences.rs`, `provider.rs`, `src/notch/provider.ts`, `src/notch/Notch.tsx`)
- [x] T006 [US1] Ícone do Gemini (Lobe Icons) em `src/notch/providerLogos.ts` e avisos de terceiros

## Fase 3: História 2 (P1), dado não confiável

- [x] T007 [US2] Erros classificados (sem login, login vencido, limite, CLI antigo) e os estados de ponta a ponta em `src-tauri/src/gemini/mod.rs` e `providers.rs`, com teste de vazamento
- [x] T008 [US2] Textos de login, não instalado e sem medição em `src/notch/usageText.ts`, com `src/notch/gemini.test.tsx`

## Fase 4: História 3 (P2), Configurações

- [x] T009 [US3] Linha do Gemini em Provedores (vem da lista do notch), com teste da linha de estado

## Fase 5: Todas as IAs no notch (FR-010)

- [x] T010 `MAX_ROWS`/`MAX_PARTS` = número de IAs; "+N" removido de `Notch.tsx` e `notch.css`; casos de 5 IAs em `tests/fixtures/notch-rows-cases.json` e em `gemini.test.tsx`; conferido em captura das 6 formas

## Fase 6: Acabamento

- [x] T011 PRIVACY.md, aviso do instalador, README e THIRD-PARTY-NOTICES com o Gemini
- [x] T012 Versão 1.0.0, a primeira oficial (era 0.18.0; decisão do Rodrigo, 01/01/2027)
- [x] T013 Revisão do qa-engineer (ajustes aplicados: erros só pela saída de erro e por palavra inteira, primeiro login vs login vencido, balde estranho de terceiros não derruba a leitura, filho do CLI com a saída aberta, testes de reinício inválido, do estado `error` e do plano pago no card) e `/security-review` (nenhuma vulnerabilidade de alta confiança)
- [x] T015 Card de detalhes 20% menor sem mudar o notch (FR-011): `CARD_SIZE` 0,8 e `card_width` em `src-tauri/src/placement.rs` (reserva das laterais e largura do card aberto em `notch_window.rs`); variáveis próprias do card em `src/notch/themeToCss.ts` e `src/notch/notch.css`; testes em `placement.rs` e `themeToCss.test.ts`
- [x] T016 Padrão aparece como 100% (FR-012): `scale_percent`, `scale_from_percent`, `step_scale` e faixa 50% a 175% em `src-tauri/src/placement.rs`; `MIN_SCALE`/`MAX_SCALE` em `preferences.rs`; `defaultScale` na tela (`settings_window.rs`, `src/settings/Settings.tsx`, `types.ts`); testes nos dois lados
- [x] T017 Geral no layout novo (FR-013): chaves com explicação em `src/settings/Settings.tsx`, atalho em chips com Alterar e × em `src/settings/ShortcutField.tsx`, estilos em `settings.css`; teste em `Settings.test.tsx`
- [x] T014 Validação do Rodrigo no Windows (SC-001): "Perfeito!" em 01/01/2027
