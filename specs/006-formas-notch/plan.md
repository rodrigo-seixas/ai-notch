# Plano de Implementação: Formas do notch (primeira leva)

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Nota**: toda a documentação do projeto é em português (Brasil).

## Resumo

A spec 006 traz três formas para o notch: Pílula, que já existe, Cartão e Gota. A forma vem do tema e pode ser trocada nas Configurações.

- **Forma efetiva:** o Rust decide qual forma desenhar a partir do tema, da preferência e da borda. A Gota solta vira Pílula. O frontend recebe a forma pronta no `NotchState`.
- **Medidas:** saem de uma seção nova e opcional do tema, `shapes`, com padrões. O Rust calcula o tamanho da janela de cada forma.
  - No Cartão e na Gota, o tamanho depende de quantas IAs aparecem. O Rust conta as IAs com a mesma regra do frontend (`codexInNotch`, spec 005), conferida por uma tabela comum. Assim a janela já nasce com o tamanho certo.
- **Desenho:**
  - Pílula e Cartão continuam em CSS, com `border-radius`.
  - A Gota é um SVG atrás do conteúdo. O caminho dela sai de uma função TypeScript conferida contra uma tabela comum com o Rust.
- **Cliques fora da forma (FR-007):** a região da janela passa a seguir a forma também com o notch visível.
  - Pílula e Cartão usam um retângulo arredondado.
  - A Gota usa um polígono com o contorno dela.
  - Nas duas, o contorno é ampliado pela margem da sombra, para a sombra continuar aparecendo (research.md R2).
- **Troca de forma:** passa pelo mesmo caminho que reencosta o notch na borda depois de mudar o tamanho (`settle_with_edge`), para a forma nova não desgrudar nem sair da tela (FR-003a).
- **Card de detalhes:** a janela fechada tem no mínimo a largura mínima do card mais as margens. A sobra fica transparente pela região, e o card nunca abre mais estreito que 200 px (FR-003b).

## Contexto Técnico

**Linguagem/Versão**: Rust 2024 (backend), TypeScript 5 com React 19 (frontend)

**Dependências principais**: Tauri 2 e `windows-sys` 0.61, que já estão no projeto. `CreateRoundRectRgn` e `CreatePolygonRgn` ficam em `Win32_Graphics_Gdi`, que já está ligada. Não entra crate, feature nem pacote npm novo.

**Armazenamento**: `preferences.json`, com o campo novo `shape`; tema JSON, com o campo `shape` aceitando os valores novos e a seção nova `shapes`

**Testes**:
- `cargo test`: tema, preferências, forma efetiva, tamanho da janela e região.
- Vitest com jsdom: classes da forma, linhas do Cartão, Gota com 1 a 4 IAs e caminho do SVG.
- Validação manual no Windows, pelo quickstart.

**Plataforma alvo**: Windows 10/11

**Tipo de projeto**: app desktop (Tauri)

**Metas de desempenho**:
- A troca de forma aparece em menos de 1 s (SC-001).
- Parado, a CPU fica abaixo de 1% e a memória no patamar da v0.7.1 (SC-005).

**Restrições**:
- Os cliques fora do desenho passam para trás (SC-003).
- Nenhuma leitura contínua do cursor.
- O percentual fica nítido com o notch visível (FR-010).

**Escala/Escopo**: 4 histórias, 2 PRs, versões 0.8.0 e 0.8.1 (ver "Ordem de entrega")

## Verificação da Constituição

*GATE: precisa passar antes da pesquisa da Fase 0 e ser reavaliado depois do design da Fase 1.*

| Princípio | Como esta feature atende | Status |
|---|---|---|
| I. Credenciais só leitura | Não toca credenciais | ✅ |
| II. Fixtures antes da integração | Forma, tamanho e região testados sem janela real. O caso de 3 e 4 IAs é testado com dados de teste. Teste no Windows a cada PR | ✅ |
| III. Honestidade do dado | O Cartão mostra o estado de cada IA e nunca 0% no lugar de "não sei". A Gota com 3 ou mais IAs avisa que há outras (FR-006a) | ✅ |
| IV. Leveza e simplicidade | Sem dependência nova. A região só muda quando a forma, o tamanho ou o estado mudam | ✅ |
| V. Qualidade | Os casos de borda de escala (100% a 200%) e de troca com o card aberto viram teste | ✅ |
| VI. Rastreabilidade | Decisões em [research.md](research.md) | ✅ |
| VII. Personalização | A forma e as medidas vêm do tema e ficam salvas | ✅ |

**Reavaliação depois do design** (com a revisão de QA de 28/12/2026): sem violações. A região ampliada pela margem (R2) deixa uma faixa em volta da forma que ainda segura cliques, da largura da margem do layout (10 px no tema padrão, mais com sombras maiores). Hoje toda a margem já segura cliques, então a mudança só melhora. Fica registrado como limitação conhecida.

## Estrutura do Projeto

### Documentação (desta feature)

```text
specs/006-formas-notch/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── theme-shapes.md
│   └── shape-ipc.md
├── checklists/requirements.md
└── tasks.md
```

### Código-fonte (raiz do repositório)

```text
src-tauri/src/
├── theme.rs            # shape aceita pill, card e drop; seção shapes
├── preferences.rs      # shape: Option<Shape>, leitura tolerante
├── placement.rs        # forma efetiva, tamanho por forma, região da forma
├── window_region.rs    # região arredondada ou em polígono
├── provider.rs         # quantas IAs aparecem no notch (regra da spec 005)
├── notch_window.rs     # forma e linhas no estado; troca de forma reencosta na borda
└── settings_window.rs  # set_shape e a lista de formas
src/
├── notch/Notch.tsx, CardRows.tsx (novo), DropShape.tsx (novo), shapePath.ts (novo)
├── notch/themeToCss.ts, notch.css, App.tsx
└── settings/Settings.tsx (escolha da forma)
tests/fixtures/
├── shape-drop-cases.json   # medidas da Gota, conferidas pelo Rust e pelo TS
└── themes/formas-*.json    # temas válidos e inválidos
```

**Decisão de estrutura**: segue a estrutura das specs 004 e 004b. Os arquivos novos são só do frontend.

## Ordem de entrega

1. **PR 1 (histórias 1, 2 e a parte da 4 que vale para o Cartão), versão 0.8.0.** Troca de forma, Cartão e região arredondada. O Rodrigo testa a troca de forma antes de a Gota começar, como combinado em 28/12/2026.
2. **PR 2 (história 3 e o resto da 4), versão 0.8.1.** Gota, região em polígono e o roteiro completo da história 4.
