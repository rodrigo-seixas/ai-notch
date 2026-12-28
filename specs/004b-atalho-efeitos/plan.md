# Plano de Implementação: Traço mais fácil de achar, atalho de teclado e novos efeitos

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Nota**: toda a documentação do projeto é em português (Brasil).

## Resumo

A spec 004b fecha três pontos do teste da v0.6.0 e traz o atalho de teclado (P03) e os efeitos Zoom e Desfoque (parte de P04).

- **Traço:** fica mais grosso (até 8 px físicos), ganha uma borda clara e ocupa uma fração da largura da pílula (padrão de 50%). A região da janela acompanha a largura e a espessura novas.
- **Fade:** a duração padrão sobe de 180 para 320 ms, com curva `ease-in-out`. As transições em CSS já continuam do ponto onde estão quando são interrompidas.
- **Atalho:** usa `RegisterHotKey` do Win32 na janela do notch, que já tem um subclass para a moldura (spec 004, R1). Assim não entra dependência nova, e a recusa do sistema já diz "em uso".
- **Zoom e Desfoque:** são CSS no mesmo caminho de Fade e Deslizar (`transform: scale` a partir da borda, e `filter: blur`).

## Contexto Técnico

**Linguagem/Versão**: Rust 2024 (backend), TypeScript 5 com React 19 (frontend)

**Dependências principais**: Tauri 2 e `windows-sys` 0.61 (já presentes). Não entra crate nem pacote npm novo.

**Armazenamento**: `preferences.json` (campo novo `shortcut`); tema JSON (campos novos na seção `visibility`)

**Testes**: `cargo test` (geometria, tema, preferências, leitura do atalho), Vitest com jsdom (efeitos, traço, gravação do atalho), validação manual no Windows (quickstart)

**Plataforma alvo**: Windows 10/11

**Tipo de projeto**: app desktop (Tauri)

**Metas de desempenho**: notch visível em até 300 ms depois do atalho (SC-004); CPU abaixo de 1% parado; memória em repouso abaixo de 50 MB (SC-007)

**Restrições**: cliques a partir de 9 px da borda chegam ao app de baixo (SC-003); sem leitura contínua do cursor ou do teclado; reduzir movimento respeitado

**Escala/Escopo**: 3 histórias, 3 PRs (um por história), versões 0.6.1, 0.7.0 e 0.7.1 (ver "Ordem de entrega")

## Verificação da Constituição

*GATE: precisa passar antes da pesquisa da Fase 0 e ser reavaliado depois do design da Fase 1.*

| Princípio | Como esta feature atende | Status |
|---|---|---|
| I. Credenciais só leitura | Não toca credenciais | ✅ |
| II. Fixtures antes da integração | Leitura do atalho, geometria do traço e efeitos testados sem janela real; teste no Windows a cada PR | ✅ |
| III. Honestidade do dado | Efeitos não deixam o percentual desfocado ou cortado com o notch visível (FR-015) | ✅ |
| IV. Leveza e simplicidade | Sem dependência nova; atalho por mensagem do sistema, sem leitura contínua | ✅ |
| V. Qualidade | Reduzir movimento vale para os efeitos novos; aviso quando o atalho é recusado | ✅ |
| VI. Rastreabilidade | Decisões em [research.md](research.md) | ✅ |
| VII. Personalização | Padrões novos vêm do tema; atalho e efeito salvos. Exceção consciente, registrada na revisão de QA da história 3: a escala do Zoom (0,6) e o desfoque (8 px) são fixos, como a região de 8 px do traço; vão para o tema se algum tema precisar mudá-los | ✅ |

**Reavaliação depois do design**: sem violações.

## Estrutura do Projeto

### Documentação (desta feature)

```text
specs/004b-atalho-efeitos/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── theme-visibility-004b.md
│   └── shortcut-ipc.md
└── tasks.md
```

### Código-fonte (raiz do repositório)

```text
src-tauri/src/
├── theme.rs            # campos novos do traço; Effect::Zoom e Effect::Blur
├── preferences.rs      # shortcut: Option<String>, leitura tolerante
├── placement.rs        # strip_region com largura relativa e 8 px
├── shortcut.rs         # NOVO: ler e escrever "Ctrl+Alt+N", registrar no Win32
├── window_region.rs    # subclass também recebe WM_HOTKEY
├── notch_window.rs     # alternar o notch pelo atalho
└── settings_window.rs  # comandos set_shortcut e clear_shortcut
src/
├── notch/themeToCss.ts, notch.css, reveal.ts, App.tsx
└── settings/Settings.tsx (gravar o atalho, efeitos novos)
```

**Decisão de estrutura**: mesma estrutura da spec 004; o único módulo novo é `shortcut.rs`.

## Ordem de entrega

1. PR 1, história 1: traço e Fade. Versão 0.6.1, publicável sozinha.
2. PR 2, história 2: atalho de teclado. Versão 0.7.0.
3. PR 3, história 3: Zoom e Desfoque. Versão 0.7.1.
