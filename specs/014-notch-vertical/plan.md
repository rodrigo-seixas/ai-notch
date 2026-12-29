# Plano de implementação: Notch vertical nas bordas laterais

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-29 | **Spec**: [spec.md](spec.md)

## Resumo

A borda ganha `left` e `right`. Nas laterais, o Rust troca a largura e a altura da Pílula, reserva espaço do lado de dentro da tela para o card abrir sem mover a janela, e calcula o encaixe, a região, o traço e o card na vertical. O frontend empilha os anéis, gira os textos, move o traço e os efeitos para a lateral e redimensiona pelo eixo vertical.

## Contexto técnico

- Tauri 2, Rust (`placement.rs`, `preferences.rs`, `notch_window.rs`), React + TypeScript (`App.tsx`, `notch.css`, `themeToCss.ts`, `pointer.ts`).
- Testes: `cargo test` (geometria em `placement.rs`), Vitest (classes, variáveis CSS, ponteiro).

## Verificação da constituição

- Princípio VII (aparência só pelo tema): nenhuma cor ou medida nova no CSS; as medidas vêm do tema e do Rust.
- Credenciais: não toca.
- Testes antes do merge: cada FR tem teste (tasks.md).

## Decisões (pesquisa)

- **R1 Encaixe**: `choose_edge` mede a distância às quatro bordas da área útil e escolhe a menor dentro do `snapDistance`; no modo escondido, a menor sempre. Empate entre topo e lateral fica com o topo (o comportamento de antes).
- **R2 Layout vertical**: nas laterais, a Pílula tem largura = altura do tema e altura = largura do tema para as linhas (`width_for(rows)`); o raio é o mesmo. A janela tem a margem, mais uma reserva do lado de dentro com a largura do card e o espaço até ele (`reserve_side`), e a altura é a maior entre a Pílula e `CARD_RESERVE`, com a Pílula no meio. Na borda direita, a reserva fica à esquerda da Pílula; na esquerda, à direita.
- **R3 Formas**: `effective_shape` troca Gota, Furo, Dividido e Líquido por Pílula nas laterais. O Cartão não gira.
- **R4 Card**: nas laterais, o card abre ao lado (`CardSide::Left`/`Right`), centralizado na altura da Pílula e preso à área útil. Com a reserva, a janela quase nunca move; quando o card passa da janela, ela cresce (e só move o canto se precisar subir).
- **R5 Mudança de orientação**: ao soltar numa borda de outra orientação, o centro da Pílula fica no lugar ao longo da borda; da horizontal para a horizontal, nada muda (spec 004).
- **R6 Traço**: na lateral, `strip_region` é vertical: `STRIP_REGION_PX` de largura junto da borda, `stripLength` × a altura da Pílula. O frontend recebe o traço já orientado.
- **R7 Efeitos**: Deslizar usa `translateX` para fora da tela; Zoom usa `transform-origin` no meio da borda lateral.
- **R8 Redimensionar**: na vertical, as pontas são as de cima e de baixo, a distância é medida em y e a meia altura é a referência.
- **R9 Reabrir**: com o monitor salvo ausente, a lateral volta para o topo, como a base.

## Estrutura

- `src-tauri/src/preferences.rs`: `Edge::Left`, `Edge::Right`.
- `src-tauri/src/placement.rs`: `is_side`, `layout_for`, `effective_shape`, `choose_edge`, `origin_at_edge`, `settle_with_edge`, `place_at_edge`, `edge_after_reopen`, `strip_region`, `card_placement`.
- `src-tauri/src/notch_window.rs`: passa a borda para o card.
- `src/notch/types.ts`, `src/App.tsx`, `src/notch/notch.css`, `src/notch/themeToCss.ts`, `src/notch/pointer.ts`.

## Contrato

[contracts/side-edges.md](contracts/side-edges.md).

## Ajustes da revisão de QA

- No empate de distância, fica a borda atual: perto do canto, a Pílula em pé presa à área útil empatava com o topo ou a base, e o `settle` seguinte trocava a borda. Teste: um segundo `settle` não muda nada.
- Uma lateral encostada em outro monitor não conta como borda: o traço ficaria no caminho do mouse entre os monitores.
- Nas laterais, a janela tem folga acima e abaixo da forma (`CARD_RESERVE` − altura da forma, de cada lado), para o card mais alto caber preso ao topo ou ao pé da área útil sem a janela mover o canto.
- O percentual embaixo do anel fica no tamanho do tema (sem medida nova no CSS).
- Reduzir movimento também desliga o Deslizar das laterais.
- Testes novos: barra de tarefas na lateral, borda compartilhada, card perto da base, região da direita, aviso de forma no Rust.
