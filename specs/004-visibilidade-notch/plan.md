# Plano de Implementação: Notch escondido que aparece ao passar o mouse

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Nota**: este documento é preenchido pelo comando `/speckit-plan`. Toda a documentação do projeto é em português (Brasil).

## Resumo

A janela do notch passa a ter uma **região** do Windows (`SetWindowRgn`): o que fica fora da região não existe para o mouse nem é desenhado, e os cliques chegam ao app de baixo. No modo escondido, a região é só o traço na borda; ao parar o mouse sobre ele, a região volta a ser a janela inteira e a página anima a pílula (fade ou deslizar). A janela não muda de tamanho nem de lugar para esconder ou mostrar, então não há quadro fantasma. O mesmo truque resolve o card acima do notch na borda de baixo: a janela já nasce com espaço para o card, e a região só abre esse espaço quando o card abre. Ao soltar o notch perto do topo ou da base, ele gruda na borda da área de trabalho. As opções ficam numa seção nova das Configurações, e os padrões vêm de uma seção `visibility` do tema.

## Contexto Técnico

**Linguagem/Versão**: Rust estável (edição 2024), TypeScript 6, React 19

**Dependências principais**: nenhuma nova. Região da janela pelo `windows-sys` que já existe (recurso novo `Win32_Graphics_Gdi`). Efeitos em CSS.

**Armazenamento**: `preferences.json` da spec 002 ganha `visibility` (modo, borda, efeito, opacidade). Campos novos com padrão: preferências antigas continuam válidas.

**Testes**: `cargo test` para a geometria pura (traço, região, grudar na borda, card acima) e para as preferências e o tema; Vitest para a máquina de aparecer e sumir (`reveal.ts`, com relógio falso) e para a seção das Configurações. A região e os efeitos são validados no Windows pelo Rodrigo (gate da Fase 3).

**Plataforma alvo**: Windows 10 e 11

**Tipo de projeto**: app desktop (Tauri)

**Metas de desempenho**: abaixo de 1% de CPU parado e sem aumento de memória em relação ao modo sempre visível (SC-005); notch totalmente visível em até 400 ms depois de o mouse parar (SC-001)

**Restrições**: nada de ler a posição do cursor em laço (FR-007); a página do notch não é suspensa no modo escondido, porque precisa perceber o mouse no traço

**Escala/Escopo**: 3 histórias, 19 requisitos, cerca de 20 tarefas

## Verificação da Constituição

*GATE: precisa passar antes da pesquisa da Fase 0 e ser reavaliado depois do design da Fase 1.*

| Princípio | Como esta feature atende | Status |
|---|---|---|
| I. Credenciais só leitura | Não toca credenciais | ✅ |
| II. Fixtures antes da integração | Geometria e máquina de aparecer testadas sem janela real; gate no Windows antes das histórias 2 e 3 | ✅ |
| III. Honestidade do dado | Os anéis continuam atualizados com o notch escondido; opacidade mínima de 30% | ✅ |
| IV. Leveza e simplicidade | Sem laço de cursor; sem dependência nova; a região não muda o tamanho da janela | ✅ com a ressalva de [R6](research.md#r6-memória) |
| V. Qualidade | Aviso de contraste para a opacidade; reduzir movimento respeitado | ✅ |
| VI. Rastreabilidade | Decisões em research.md | ✅ |
| VII. Personalização | Todos os padrões novos vêm do tema; a escolha do usuário é salva | ✅ |

**Reavaliação depois do design**: sem violações.

## Estrutura do Projeto

### Documentação (desta feature)

```text
specs/004-visibilidade-notch/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── theme-visibility.md   # seção `visibility` do tema
│   └── appearance-ipc.md     # comandos e estado novos
├── checklists/requirements.md
└── tasks.md
```

### Código-fonte (raiz do repositório)

```text
src-tauri/src/
├── placement.rs        # + grudar na borda, traço, região, card acima sem mover
├── preferences.rs      # + Visibility (modo, borda, efeito, opacidade)
├── theme.rs            # + seção `visibility` com padrões
├── notch_window.rs     # + região da janela (Windows), set_revealed, estado novo
├── window_region.rs    # NOVO: SetWindowRgn isolado (Windows) e simulado fora dele
└── settings_window.rs  # + comandos da seção Aparência, aviso de contraste
src/
├── notch/reveal.ts     # NOVO: máquina pura de aparecer e sumir (tempos do tema)
├── notch/notch.css     # + traço, efeitos fade e deslizar, reduzir movimento
├── App.tsx             # liga o traço, a máquina e a região
└── settings/Settings.tsx  # + seção Aparência
```

**Decisão de estrutura**: a chamada ao Windows fica num módulo pequeno (`window_region.rs`); toda a conta de retângulos fica em `placement.rs`, que é puro e já testado.

## Controle de Complexidade

| Item | Por que é necessário | Alternativa mais simples rejeitada porque |
|---|---|---|
| Região da janela (Win32) | Esconder sem mudar tamanho nem posição: sem quadro fantasma, e cliques passam fora do traço | Encolher a janela até o traço: na borda de baixo a janela precisa subir para crescer, e isso já causou o quadro fantasma da spec 003 |
