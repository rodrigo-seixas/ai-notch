# Tarefas: Nova tela de Configurações

**Entrada**: documentos em `specs/008-tela-configuracoes/`

**Testes**: pedidos pela constituição.

## Fase 1: Preparação

- [x] T001 Dependências: `lucide-react` em `package.json` e `tauri-plugin-opener` em `src-tauri/Cargo.toml`, registrado em `src-tauri/src/lib.rs`

## Fase 2: Base no Rust

- [x] T002 `src-tauri/src/settings_window.rs`: janela 720×520; `scale` na `SettingsView`; comando `set_scale_exact` (limite 0,5–2); comando `open_policy_link` com URLs fixas ([contracts/settings-ipc.md](./contracts/settings-ipc.md)); permissões em `build.rs` e `capabilities/settings.json`, com `core:window:allow-destroy` (o `allow-close` não é preciso). Testes: limite da escala; `kind` desconhecido dá erro; as duas URLs batem com o contrato

## Fase 3: Histórias 1 e 2 (P1) 🎯 PR 1 da 0.10.0

- [x] T003 [P] [US2] `src/settings/snapshot.ts` (novo): retrato das 9 preferências e `undoSteps(snapshot, current)` na ordem de research.md R1; testes em `snapshot.test.ts`: sem mudança, nenhum passo; cada preferência sozinha; todas juntas na ordem; mudança vinda de fora (atualização, provedores) não entra
- [x] T004 [US1] Painéis (ficaram como seções dentro de `src/settings/Settings.tsx`, sem arquivo por painel) com as opções de hoje, sem mudar o que fazem (FR-003), e o Sobre com os dois links (FR-010)
- [x] T005 [US1] `src/settings/Settings.tsx`: abas verticais acessíveis (research.md R5) com ícones `aria-hidden`; testes: Geral selecionada ao abrir, setas/Home/End, `aria-selected` e `aria-controls`, cada opção na seção certa
- [x] T006 [US2] Rodapé com Cancelar e Salvar e o X da janela (`main.tsx`, research.md R3): Salvar desabilitado sem mudança; Cancelar e X chamam os passos de `undoSteps` e fecham; falha mantém a tela aberta com o aviso (FR-009); testes com a API falsa
- [x] T007 [P] [US1] `src/settings/settings.css`: grade menu/painel/rodapé, tema claro e escuro, contraste de 4,5:1 (FR-011)
- [ ] T008 Revisão do QA, versão continua 0.9.x até a 0.10.0 (a versão sobe no último PR do lote); todas as checagens
- [ ] T009 Validação do Rodrigo no Windows: Cenário A
