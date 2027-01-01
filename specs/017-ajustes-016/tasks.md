# Tasks: Ajustes da 0.16.0

- [x] T001 Permissão de `set_notch_providers` em `src-tauri/build.rs` e `src-tauri/capabilities/settings.json`; teste `scripts/commands.test.mjs` no `npm run test:node` (FR-001)
- [x] T002 Colunas "No notch" e "Ordem" nas linhas de Provedores em `src/settings/Settings.tsx` e `src/settings/settings.css` (FR-002)
- [x] T003 Só o ícone e o "!" sem leitura em `src/notch/Notch.tsx` (FR-003)
- [x] T004 Seis formas numa linha em `src/settings/settings.css` (FR-004)
- [x] T005 Versão 0.16.1
- [x] T006 Login do Claude: o Rodrigo rodou `claude` no terminal e o consumo voltou (não era bug); o aviso já explica que o login é o do Claude Code neste computador e que `claude` no terminal o renova (`src/notch/usageText.ts`)
- [x] T007 Revisão do qa-engineer e ajustes: "!" vermelho só para login e erro, "—" neutro para aguardando, dado antigo e sem medição, em todas as formas, com rótulo próprio (`src/notch/Notch.tsx`); teste de permissões varre `src/` e pega a última linha do `generate_handler!`; toda IA tem linha em Provedores (setas alinhadas), sem aviso repetido, com a dica de quando a IA aparece; alvos de clique maiores; nome da forma quebra em janela estreita
- [x] T008 Validação do Rodrigo no Windows (01/01/2027)

## Pendência para depois

- Deixar mais claro, fora do card, como renovar o login do Claude Code (pedido do Rodrigo em 01/01/2027: "deixar essa informação em algum local que fique mais claro o processo"). Candidatos: a linha do Claude em Provedores e a primeira execução.
