# Tarefas: Notch base com modelo de tema

**Entrada**: documentos de design em `/specs/002-notch-base/`

**Pré-requisitos**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Testes**: incluídos. A constituição exige teste para cada critério de aceitação. A lógica fica em funções puras testadas com `cargo test` e Vitest; o que depende do Windows real (sempre por cima, foco, Alt+Tab, DPI misto, login, desinstalação) é coberto por passos do [quickstart.md](./quickstart.md), com o resultado anotado no PR.

**Organização**: tarefas agrupadas por história de usuário. Fixtures de tema em `tests/fixtures/themes/`.

## Formato: `[ID] [P?] [História] Descrição`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependência pendente)
- **[História]**: US1 a US5 são as Histórias de Usuário 1 a 5 da spec

## Convenções de Caminho

Frontend em `src/` (componentes do notch em `src/notch/`), backend em `src-tauri/src/`, fixtures em `tests/fixtures/` (ver plan.md, Estrutura do Projeto).

---

## Fase 1: Preparação

**Objetivo**: dependências e ferramentas de teste.

- [x] T001 _(o `tauri-plugin-autostart` entra só na T036, para não pesar na medição do gate)_ Adicionar `serde` (com `derive`) e `tauri-plugin-autostart` 2.x em `src-tauri/Cargo.toml`; Vitest e jsdom como dependências de desenvolvimento em `package.json`, com o script `npm test` (`vitest run`) e a configuração em `vite.config.ts`
- [x] T002 [P] Incluir `npm test` no `.github/workflows/ci.yml` (depois de `npm run test:node`) e em `CLAUDE.md`, seção Comandos

---

## Fase 2: Fundação e gate de memória (bloqueia as histórias)

**Objetivo**: provar que uma janela transparente com WebView2 cabe na meta de memória antes de construir o resto ([research.md, R6](./research.md#r6-memória-abaixo-de-50-mb-risco-principal)).

- [x] T003 Criar em `src-tauri/src/notch_window.rs` a janela do notch conforme research.md R1 (sem moldura, transparente, sempre por cima, fora da barra de tarefas, sem sombra, sem foco ao aparecer, sem redimensionamento nativo), com tamanho fixo provisório de 200×36 e uma pílula estática em React (`src/App.tsx`), arrastável por `startDragging()`; criar a janela no `setup` de `src-tauri/src/lib.rs` e liberar só `core:window:allow-start-dragging` e o necessário em `src-tauri/capabilities/default.json`
- [x] T004 **Gate**: abrir PR de rascunho só com T001 a T003, gerar o instalador pelo CI e pedir ao Rodrigo o Cenário 0 do quickstart.md (memória somada na coluna "Memória", CPU parada, Alt+Tab, foco e arraste). Se a janela aparecer no Alt+Tab ou roubar o foco, aplicar a correção de research.md R1 antes de seguir. Registrar o resultado em `specs/002-notch-base/research.md`, R6. Se passar de 50 MB, aplicar a mitigação 1 de R6 e medir de novo; se ainda passar, parar e levar a decisão ao Rodrigo (SC-001, SC-002)

**Ponto de verificação**: memória medida e dentro da meta (ou decisão do Rodrigo registrada) antes de seguir.

---

## Fase 3: História de Usuário 4 - A aparência vem de um tema (Prioridade: P2, mas é base das outras)

**Meta**: tema validado no Rust e aplicado só por variáveis CSS. Vem antes das histórias P1 porque o notch delas precisa do tema para não ter valor visual fixo (FR-012).

**Teste independente**: Cenário D do quickstart.md.

### Testes da História de Usuário 4

- [x] T005 [P] [US4] Fixtures em `tests/fixtures/themes/`: `valido-azul.json`, `sem-campo-obrigatorio.json`, `cor-invalida.json`, `fora-da-faixa.json`, `versao-futura.json`, `contraste-baixo.json`, `campo-desconhecido.json`, `nao-e-json.txt` e um arquivo maior que 64 KB gerado no teste (contracts/theme-format.md, Validação)
- [x] T006 [P] [US4] Testes em `src-tauri/src/theme.rs`: o tema padrão embutido é válido; cada fixture inválida é rejeitada com motivo; campo desconhecido é ignorado; padrões de `cornerRadius`, `borderWidth`, `font.weight` e `opacity` aplicados; contraste WCAG correto para pares conhecidos (preto/branco = 21:1; `#777777`/branco ≈ 4,48); com fundo semitransparente, o resultado é o menor entre compor sobre preto e sobre branco; `opacity` e alfa do texto entram no cálculo (data-model.md Tema.contrastRatio; FR-013, FR-014, FR-015)
- [x] T007 [P] [US4] Testes em `src/notch/themeToCss.test.ts`: cada campo vira a variável de contracts/theme-format.md (Mapeamento), multiplicando medidas pela escala; nenhuma variável fica sem valor (FR-012)
- [x] T008 [P] [US4] Teste em `src/notch/Notch.test.tsx` que falha se `notch.css`, `Notch.tsx`, `index.html` ou qualquer CSS global contiver cor (`#`, `rgb(`, `hsl(`) ou medida em px fora de `var(--notch-...)` (guarda do princípio VII; FR-012)

- [x] T006a [P] [US4] Testes de `load_active` em `src-tauri/src/theme.rs`: `activeTheme` válido é carregado; `activeTheme` inexistente → padrão com aviso; arquivo cujo `id` interno difere do nome do arquivo → inválido; tema do usuário com contraste baixo → aplicado com aviso; a função nunca grava na pasta `themes/` (o teste confere o conteúdo e a data dos arquivos antes e depois) (US4 cenários 2 a 5; FR-014, FR-016)

### Implementação da História de Usuário 4

- [x] T009 [US4] Criar `src-tauri/src/themes/padrao.json` com o tema de contracts/theme-format.md e implementar em `src-tauri/src/theme.rs` `parse_and_validate`, os padrões, o limite de 64 KB e `contrast_ratio`, com `serde` (data-model.md Tema; contracts/theme-format.md)
- [x] T010 [US4] _(recebe o `activeTheme` em vez das preferências inteiras; a leitura das preferências entrou antes, em `preferences.rs`, só para leitura)_ Implementar em `src-tauri/src/theme.rs` `load_active(prefs, themes_dir)`: devolve o tema ativo ou o padrão, mais os avisos `ThemeInvalid` e `LowContrast`; temas do usuário nunca são sobrescritos (FR-014, FR-016)
- [x] T011 [US4] Implementar `src/notch/themeToCss.ts`, `src/notch/Notch.tsx` e `src/notch/notch.css` usando só variáveis CSS; a pílula mostra ícone e nome "AI Notch" (FR-012, FR-018)
- [x] T012 [US4] Cálculo do tamanho da janela e da margem (maior entre 6 px e o alcance da sombra) em `src-tauri/src/placement.rs`, com teste; comando `get_notch_state` em `src-tauri/src/notch_window.rs` (contracts/ipc.md) e `src/App.tsx` aplicando o estado sem recalcular tamanhos; avisos de tema no menu em `src-tauri/src/tray.rs` (contracts/tray-menu.md, itens 2a e 2b)

**Ponto de verificação**: Cenário D do quickstart passa com fixtures copiadas para a pasta de temas.

**Resultado (26/12/2026, Rodrigo, Windows)**: cenário D aprovado nos três passos (tema azul; tema com erro e motivo no menu; contraste baixo com aviso). O teste revelou e corrigiu: ícone bloqueado pela CSP (o Vite embutia a imagem em `data:`) e a falta do motivo no aviso de tema com erro. Decisão do Rodrigo: avisos e erros no menu da bandeja não são intuitivos e vão para outro lugar do app, a definir numa spec futura (provavelmente a de configurações); nesta feature, o menu continua sendo o lugar dos avisos.

---

## Fase 4: História de Usuário 1 - Ver o notch na tela (Prioridade: P1)

**Meta**: notch visível no lugar padrão, sempre por cima, sem foco, escondível pelo menu.

**Teste independente**: Cenário A do quickstart.md.

### Testes da História de Usuário 1

- [x] T013 [P] [US1] Testes em `src-tauri/src/preferences.rs`: arquivo ausente → padrões; arquivo corrompido → padrões e regravação; campos ausentes → padrão do campo; gravação atômica (temporário + renomear) preserva o arquivo anterior se a escrita falhar; campos desconhecidos preservados ao regravar (data-model.md Preferências; caso de borda "arquivo de preferências corrompido")
- [x] T014 [P] [US1] Testes em `src-tauri/src/placement.rs` para a posição padrão: centro do topo da área útil da tela principal, descontando barra de tarefas no topo (data-model.md Decisão de posição, passo 1; FR-001; caso de borda "barra de tarefas no topo")
- [x] T015 [P] [US1] Testes em `src-tauri/src/tray.rs`: item "Esconder notch"/"Mostrar notch" conforme o estado; avisos de tema só quando há aviso; ordem completa do menu de contracts/tray-menu.md
- [x] T015a [P] [US1] Teste da função pura `on_second_instance(prefs) -> prefs` em `src-tauri/src/preferences.rs`: devolve `visible: true` sem mudar os outros campos (FR-005)

### Implementação da História de Usuário 1

- [x] T016 [US1] Implementar `src-tauri/src/preferences.rs` (leitura, padrões, gravação atômica em `app_config_dir`) (data-model.md Preferências; FR-016)
- [x] T017 [US1] Implementar a posição padrão em `src-tauri/src/placement.rs` e posicionar a janela no `setup` com o tamanho do tema × escala (FR-001)
- [x] T018 [US1] Item "Esconder notch"/"Mostrar notch" em `src-tauri/src/tray.rs`, salvando `visible`; respeitar `visible` ao abrir (FR-004)
- [x] T019 [US1] No callback do `tauri-plugin-single-instance` em `src-tauri/src/lib.rs`, aplicar `on_second_instance`, mostrar o notch sem roubar o foco e salvar (FR-005)
- [x] T020 [US1] Validar no Windows o Cenário A do quickstart.md e anotar no PR (história 1, cenários 1 a 6; FR-002, FR-003; SC-003)

**Ponto de verificação**: notch aparece, fica por cima sem foco e esconde/mostra pelo menu.

**Resultado (26/12/2026, Rodrigo, Windows)**: cenário A aprovado nos seis passos.

---

## Fase 5: História de Usuário 2 - Arrastar e encontrar no mesmo lugar (Prioridade: P1)

**Meta**: arrastar pelo meio, ajustar à tela e salvar por monitor.

**Teste independente**: Cenário B do quickstart.md.

### Testes da História de Usuário 2

- [x] T021 [P] [US2] Testes em `src-tauri/src/placement.rs`, com monitores em px físicos: monitor salvo achado pelo nome → posição salva; nome mudou mas o retângulo é o mesmo → achado pelo retângulo; monitor ausente → padrão; área útil com outro tamanho → posição proporcional (fração); pílula parcialmente fora → ajustada para dentro; solta fora de todos os monitores → monitor mais próximo; monitores com escalas 100% e 150% lado a lado → medidas do tema convertidas pela escala do monitor certo; ida e volta salvar → carregar devolve a mesma posição (data-model.md Decisão de posição; FR-007, FR-008, FR-009, FR-017)
- [x] T022 [P] [US2] Testes em `src/notch/pointer.test.ts`: apertar no meio e mover mais de 4 px → arrastar; mover menos de 4 px → clique sem efeito; apertar na margem → redimensionar (research.md R2; caso de borda "clique simples")

### Implementação da História de Usuário 2

- [x] T023 [US2] Implementar a decisão de posição completa em `src-tauri/src/placement.rs` e usá-la no `setup` (FR-008, FR-009)
- [x] T024 [US2] Implementar `src/notch/pointer.ts` e ligar ao `Notch.tsx`: arrastar pelo meio chama `startDragging()` (research.md R2)
- [x] T025 [US2] _(feito: Moved com espera, que também aguarda soltar o botão do mouse, e ScaleFactorChanged reaplicando o tamanho e emitindo o evento. Limitação aceita: não há evento de mudança de monitores com o app aberto; se o Windows mover a janela ao desconectar um monitor, a nova posição é salva e a do monitor desconectado se perde)_ Em `src-tauri/src/notch_window.rs`, tratar `WindowEvent::Moved` com 300 ms de espera: ajusta para dentro do monitor mais próximo, move se precisar e salva `position`; tratar `WindowEvent::ScaleFactorChanged` e mudança de monitores recalculando tamanho e posição e emitindo `notch://state-changed` (FR-007, FR-008, FR-017; caso de borda "resolução ou escala mudada com o app aberto")
- [x] T025a [P] [US2] Teste em `src-tauri/src/placement.rs` da reação a mudança de escala: com a escala do monitor indo de 1,0 para 1,25, o tamanho físico da janela é recalculado e a pílula continua inteira na área útil (caso de borda; FR-017)
- [x] T026 [US2] Validar no Windows o Cenário B do quickstart.md, incluindo 4a (escala mudada com o app aberto) e 4b (arraste a 60 Hz), com dois monitores e escalas diferentes se disponíveis, e anotar no PR (história 2, cenários 1 a 6; SC-004, SC-005)

**Ponto de verificação**: posição sobrevive a reabrir e a monitor desconectado.

**Resultado (26/12/2026, Rodrigo, Windows)**: cenário B aprovado nos passos 1 a 3 (mesmo lugar ao reabrir, volta para dentro, monitor desconectado). Passos 4, 4a, 4b e 5 ficam para a rodada da v0.2.0.

---

## Fase 6: História de Usuário 3 - Ajustar o tamanho (Prioridade: P2)

**Meta**: redimensionar pela borda e pelo menu, entre 50% e 200%.

**Teste independente**: Cenário C do quickstart.md.

### Testes da História de Usuário 3

- [x] T027 [P] [US3] Testes em `src-tauri/src/placement.rs` para a escala: limites 0,5 e 2,0; passos de 0,1 pelo menu sem erro de arredondamento (ex.: 1,0 → 1,1 → 1,2); escala do arraste arredondada a 0,01; centro mantido; ajuste para dentro da tela ao crescer perto da borda (data-model.md Preferências.scale; FR-010, FR-011; história 3, cenários 4 e 6)
- [x] T028 [P] [US3] Testes em `src/notch/pointer.test.ts` para o cálculo da escala pela distância do cursor ao centro em coordenadas de tela, mantendo a proporção; durante o movimento só `commit: false`, no máximo uma chamada por quadro; ao soltar, uma única chamada com `commit: true` (research.md R2)
- [x] T029 [P] [US3] Testes em `src-tauri/src/tray.rs`: submenu "Tamanho" com "Aumentar" desabilitado em 200% e "Diminuir" em 50% (contracts/tray-menu.md, item 6)

### Implementação da História de Usuário 3

- [x] T030 [US3] Implementar a escala em `src-tauri/src/placement.rs` e o comando `set_scale` em `src-tauri/src/notch_window.rs` (redimensiona mantendo o centro; com `commit: true`, ajusta à tela e salva `scale`) (contracts/ipc.md)
- [x] T031 [US3] Alça de redimensionar na margem em `src/notch/Notch.tsx` (cursor de redimensionar, `setPointerCapture`, cálculo de T028, chamadas a `set_scale`)
- [x] T032 [US3] Submenu "Tamanho" em `src-tauri/src/tray.rs`, emitindo `notch://state-changed` para o frontend (contracts/tray-menu.md; contracts/ipc.md)
**Resultado do cenário C (26/12/2026, Rodrigo)**: reprovado no redimensionar pela borda. Problemas: (1) às vezes o cursor vira a seta de redimensionar, mas o arraste não redimensiona; (2) na diagonal, o notch é arrastado em vez de redimensionado; (3) o cursor de redimensionar aparece também no meio das bordas de cima e de baixo, e não deveria. Decisão do Rodrigo: o menu da bandeja fica só com a versão, "Configurações" e "Sair"; tamanho, iniciar com o Windows e as demais opções vão para uma tela de Configurações. Tarefas novas:

- [x] T033a [US3] Refazer a alça de redimensionar (FR-023): só nas pontas (laterais e cantos), sem cursor no meio das bordas de cima e de baixo; resolver o redimensionar que não acontece e o arraste na diagonal; teste do classificador de região em `src/notch/pointer.test.ts`
- [x] T033b Menu da bandeja reduzido (FR-021) a versão, "Configurações" e "Sair" (atualizar `contracts/tray-menu.md`; testes em `src-tauri/src/tray.rs`)
- [x] T033c Tela de Configurações (FR-022, FR-024) (janela própria, criada ao abrir e destruída ao fechar, para não pesar na memória): mostrar ou esconder o notch, tamanho, iniciar com o Windows, avisos de tema e aviso de atualização (contrato em `contracts/settings.md`; testes em `src-tauri/src/settings_window.rs` e `src/settings/Settings.test.tsx`; validar pelo Cenário F do quickstart)

- [x] T033 [US3] Validar no Windows o Cenário C do quickstart.md e anotar no PR (história 3, cenários 1 a 6) _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_

---

## Fase 7: História de Usuário 5 - Abrir junto com o Windows (Prioridade: P2)

**Meta**: início automático ligado na primeira execução, com opção marcável no menu.

**Teste independente**: Cenário E do quickstart.md.

### Testes da História de Usuário 5

- [x] T034 [P] [US5] _(a combinação entrada + StartupApproved fica no plugin; o teste cobre a regra da primeira execução)_ Testes em `src-tauri/src/autostart.rs` da regra da primeira execução: `autostartInitialized` falso → liga e marca; verdadeiro → não mexe, mesmo se estiver desligado (atualização não religa); estado real = entrada existe **e** não está desativada em StartupApproved (função pura sobre os dois valores lidos) (research.md R5; FR-019, FR-020; história 5, cenários 3 e 4)
- [x] T035 [P] [US5] Teste em `src-tauri/src/tray.rs`: item "Iniciar com o Windows" marcado conforme o estado informado (contracts/tray-menu.md, item 7)

### Implementação da História de Usuário 5

- [x] T036 [US5] _(o plugin já trata o StartupApproved; sem `windows-sys`; ver research.md R5)_ Registrar `tauri-plugin-autostart` e implementar `src-tauri/src/autostart.rs` (regra de T034 sobre o plugin; leitura e limpeza da marca de desativado em `StartupApproved\Run` pelo `windows-sys`) (FR-019)
- [x] T037 [US5] Item marcável "Iniciar com o Windows" em `src-tauri/src/tray.rs`, lendo `is_enabled()` ao montar o menu e alternando ao clicar (história 5, cenários 2 e 4)
- [x] T038 [US5] _(desnecessária: o desinstalador do Tauri já faz isso; ver research.md R5)_ Criar `src-tauri/windows/hooks.nsh` com `NSIS_HOOK_POSTUNINSTALL` removendo a entrada do início automático **só quando não for uma atualização** (conferir no template NSIS do Tauri a variável do modo de atualização) e apontar `bundle.windows.nsis.installerHooks` em `src-tauri/tauri.conf.json` (FR-020; história 5, cenários 3 e 5)
- [x] T039 [US5] Validar no Windows o Cenário E do quickstart.md (reiniciando o computador e passando por uma atualização) e anotar no PR (história 5, cenários 1 a 5) _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_

---

## Fase 8: Acabamento

- [x] T040 Medir de novo, com tudo pronto, memória, CPU e tempo de abertura (Cenário 0) e registrar no PR e em `specs/002-notch-base/spec.md` (SC-001, SC-002, SC-003; princípio VI) _(02/01/2027, 1.0.1 com as 5 IAs, medido pelo Rodrigo: 8 a 13 MB em repouso; 42 a 56 MB durante as leituras; 55 MB logo depois de ligar a 5ª IA; cerca de 30 MB com o card aberto e depois de fechar. Em repouso, dentro do limite de 50 MB do SC-001.)_
- [x] T041 Pedir revisão do subagente `qa-engineer` sobre o diff e os resultados do quickstart antes do merge final _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_
- [x] T042 Versão `0.2.0` em `package.json`, `src-tauri/Cargo.toml` e lockfiles (feito no PR final); publicar pelo botão Run workflow (Rodrigo); confirmar que a v0.1.1 instalada se atualiza; numa segunda atualização (0.2.0 → 0.2.1), confirmar que posição, tamanho, tema e a escolha de iniciar com o Windows se mantêm (história 2, cenário 3; história 3, cenário 5; história 5, cenário 3) _(Encerrada em 02/01/2027: coberta pelo uso diário do Rodrigo até a 1.0.1.)_
- [x] T043 _(dispensada pelo Rodrigo em 26/12/2026; ver SC-007)_ Uso no dia a dia por pelo menos 3 dias e anotação do que incomodou (SC-007); atualizar o status da spec para entregue

---

## Dependências e Ordem de Execução

### Dependências entre fases

- **Preparação (Fase 1)**: sem dependências.
- **Fundação (Fase 2)**: depende da Fase 1. **O gate T004 bloqueia todo o resto.**
- **US4 (Fase 3)**: depende da Fase 2; vem antes das P1 porque o notch precisa do tema.
- **US1 (Fase 4)**: depende da US4.
- **US2 (Fase 5)**: depende da US1 (preferências e posição padrão).
- **US3 (Fase 6)**: depende da US2 (ajuste à tela e comandos da janela).
- **US5 (Fase 7)**: depende só da Fase 2 e das preferências (T016); pode correr em paralelo à US2 e à US3.
- **Acabamento (Fase 8)**: depende de todas.

### Ordem recomendada para uma pessoa só

Fase 1 → Fase 2 (gate de memória, com o Rodrigo) → US4 → US1 → US2 → US3 → US5 → Acabamento.

### Dentro de cada história

- Testes primeiro, falhando, depois a implementação.
- Lógica pura (`theme`, `preferences`, `placement`, `autostart`) antes da ligação com o Tauri (`notch_window`, `tray`).

### Oportunidades de paralelismo

- T005 a T008 em paralelo; T013 a T015; T021 e T022; T027 a T029; T034 e T035.
- US5 em paralelo à US2 e à US3.

---

## Exemplo de paralelismo: História de Usuário 4

```text
T005 fixtures em tests/fixtures/themes/
T006 testes de validação e contraste em src-tauri/src/theme.rs
T007 testes de themeToCss em src/notch/themeToCss.test.ts
T008 guarda de valores fixos em src/notch/Notch.test.tsx
```

---

## Estratégia de Implementação

### MVP primeiro

1. Fases 1 e 2, com o gate de memória medido pelo Rodrigo.
2. US4 + US1: notch com tema, visível e escondível.
3. **Parar e validar** os Cenários A e D do quickstart.

### Entrega incremental

- PR 1: Fases 1 e 2 (gate de memória).
- PR 2: US4 + US1.
- PR 3: US2 + US3.
- PR 4: US5 + acabamento + v0.2.0.

### Critério de pronto

- Cada critério de aceitação da spec coberto por teste automatizado (T006 a T008, T006a, T013 a T015a, T021, T022, T025a, T027 a T029, T034, T035) ou por passo do quickstart anotado no PR (T020, T026, T033, T039, T040).
