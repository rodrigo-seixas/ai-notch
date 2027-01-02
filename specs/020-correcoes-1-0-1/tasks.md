# Tasks: Correções da 1.0.1

- [x] T001 "!" como selo no canto de cima no Furo (`notch__alert--badge`) em `src/notch/Notch.tsx` e `src/notch/notch.css`; `flex: none` no "!"; teste em `src/notch/Notch.test.tsx` (FR-001, FR-002)
- [x] T002 Notas da release com as cinco IAs em `scripts/release-notes.mjs` (FR-003)
- [x] T003 Sonda do login do Claude em `scripts/claude-login-probe.ps1` (investigação)
- [x] T004 Versão 1.0.1 (FR-004)
- [x] T006 Renovação pelo Claude Code em `src-tauri/src/claude/renew.rs` (procura no PATH, em `%USERPROFILE%\.local\bin` e em `%APPDATA%\npm`; uma vez a cada 30 min) e `attempt_with` em `src-tauri/src/claude/mod.rs`; testes com login sintético em pasta temporária (FR-005 a FR-007)
- [x] T007 `/security-review` (nenhuma vulnerabilidade de alta confiança) e revisão do qa-engineer (ajustes: testes do processo, nova tentativa em 5 min depois de falha, pasta própria, `sem-efeito` no log, `.exe` antes do `.cmd`, testes das notas e do selo em pé e no Dividido)
- [x] T005 Validação do Rodrigo no Windows (SC-001) e resultado da sonda _(Aprovada pelo Rodrigo em 02/01/2027; o teste do dia seguinte fica com ele, no uso.)_
