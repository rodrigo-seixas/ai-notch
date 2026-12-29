# Tarefas: Formas novas, até 3 IAs e ícones oficiais

**Entrada**: documentos em `specs/010-formas-icones/`

**Testes**: pedidos pela constituição.

## Fase 1: Base

- [x] T001 `src-tauri/src/theme.rs`: `Shape::{Punch, Split, Liquid}`, `shapes.punch`, `shapes.split`, `shapes.liquid`, `size.widthThree`, `shapes.drop.widthThree`, com padrão e validação; testes de leitura e de tema antigo
- [x] T002 `src-tauri/src/placement.rs`: `parts_geometry`, layout das 3 formas e da Pílula e Gota com 3 IAs; `Region::Union` e a região das partes (research.md R2); testes com a fixture `tests/fixtures/shape-parts-cases.json`
- [x] T003 `src-tauri/src/window_region.rs`: união com `CombineRgn`; `settings_window.rs`: 6 formas

## Fase 2: História 1 e 2 (P1)

- [x] T004 [US1] [US2] `src/notch/parts.ts`: `partsGeometry` (mesma fixture) e `shownProviders` (até 3; 4 ou mais, 2 de maior uso e "+N"); `ProviderId` já com Copilot e Grok (sem leitura no Rust), para testar 3 e 4 IAs com dados sintéticos; testes
- [x] T005 [US1] `PartsContent` em `src/notch/Notch.tsx`, `notch.css`: Furo, Dividido e Líquido (filtro goo, transição ao esconder e aparecer, reduzir movimento); testes
- [x] T006 [US2] Pílula e Gota com 3 anéis; "+N" a partir de 4; testes

## Fase 3: História 3 (P2)

- [x] T007 [US3] `src/notch/providerLogos.ts`, `Ring.tsx`, `UsageCard.tsx`: ícone oficial no anel e no título do card; `THIRD-PARTY-NOTICES.md` e README; testes

## Fase 4: História 4 (P3)

- [x] T008 [US4] `src/settings/Settings.tsx` e `settings.css`: quadrado colorido com relevo por seção; teste das classes

## Fase 5: Fechamento

- [x] T009 Versão 0.10.0 em `package.json`, `src-tauri/Cargo.toml` e lockfiles; `docs/personalizacao.md`
- [ ] T010 Revisão do QA; todas as checagens; imagens das formas com 1, 2 e 3 IAs para o Rodrigo
- [ ] T011 Validação do Rodrigo no Windows: Cenário A
