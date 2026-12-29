# Especificação da Feature: Notch vertical nas bordas laterais

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-29

**Status**: Rascunho, implementado para a validação do Rodrigo no Windows (0.14.0)

**Entrada**: descrição do usuário: "Ao invés de outro provedor, vamos para o notch vertical agora. Quero ver como vai ficar isso." (Rodrigo, 29/12/2026, 16:56). Decisão anterior (docs/personalizacao.md, P01, 26/12/2026): o notch pode ficar em qualquer borda da tela; nas laterais ele fica na vertical, e as pontas de redimensionar passam a ser em cima e embaixo.

## Contexto

Hoje o notch gruda só no topo e na base. Quem usa a barra de tarefas embaixo e muita coisa no topo da tela (abas, menus) não tem onde deixar o notch sem cobrir algo. As laterais costumam ter espaço livre. As specs 004, 004b e 006 deixaram as laterais para depois das formas, porque o notch vertical muda a geometria de cada forma.

## Esclarecimentos

### Sessão 2026-12-29

- P: O que entra nesta primeira fatia? → R (proposta do Claude, para o Rodrigo "ver como vai ficar"): a Pílula e o Cartão nas laterais, nos dois modos (sempre visível e escondido), com os efeitos, o card de detalhes e o redimensionar. A Gota, o Furo na tela, o Dividido e o Líquido viram Pílula nas laterais, como a Gota já vira Pílula quando está solta. Eles ganham a versão vertical numa spec seguinte, se o Rodrigo aprovar o formato.
- P: Como o notch vai para a lateral? → R: Do mesmo jeito que vai para o topo e a base: arrastando e soltando perto da borda (spec 004). No modo escondido, gruda na borda mais próxima, agora entre as quatro.
- P: O Cartão fica vertical? → R (proposta): não. Ele já é um bloco com uma linha por IA; nas laterais ele só encosta na borda.
- P: Textos (como "AI Notch" ou "Login") na Pílula vertical? → R (proposta): ficam na vertical, de cima para baixo, para caber na largura.

## Cenários de Usuário e Testes *(obrigatório)*

### História 1 - Deixar o notch na lateral da tela (P1)

**Teste independente**: arrasto o notch até a borda direita e solto; ele vira uma Pílula vertical encostada na borda, com os anéis um embaixo do outro.

1. **Dado** o notch na Pílula, **Quando** solto perto da borda esquerda ou direita, **Então** ele encosta nela, na vertical, com a mesma espessura e o mesmo comprimento que tinha na horizontal, e os anéis empilhados de cima para baixo.
2. **Dado** o notch na lateral, **Quando** reabro o app, **Então** ele volta na mesma lateral, na mesma altura.
3. **Dado** o notch na lateral, **Quando** arrasto para o topo, **Então** ele volta a ser horizontal.
4. **Dado** o notch na lateral, **Quando** o mouse para em cima de um anel, **Então** o card de detalhes abre ao lado do notch, para dentro da tela, sem cobrir o notch e sem sair do monitor.
5. **Dado** o notch na lateral, **Quando** arrasto a ponta de cima ou de baixo, **Então** o tamanho muda, como as pontas da horizontal.
6. **Dado** a Gota, o Furo, o Dividido ou o Líquido escolhidos, **Quando** o notch vai para a lateral, **Então** ele aparece como Pílula, e volta à forma escolhida no topo ou na base.
7. **Dado** o Cartão escolhido, **Quando** o notch vai para a lateral, **Então** o Cartão encosta na borda, sem girar.

### História 2 - Modo escondido na lateral (P1)

1. **Dado** o modo escondido com o notch na lateral, **Quando** ele some, **Então** fica um traço vertical na borda, centralizado na altura do notch.
2. **Dado** o traço na lateral, **Quando** passo o mouse nele, **Então** o notch aparece com o efeito escolhido; o Deslizar entra pela lateral e o Zoom cresce a partir do traço.
3. **Dado** o modo escondido, **Quando** solto o notch em qualquer lugar, **Então** ele gruda na borda mais próxima, entre as quatro.

### Casos de borda

- Barra de tarefas na lateral: o notch encosta na área útil, ao lado da barra.
- Monitor da lateral salva desconectado: o notch volta ao topo do monitor principal (como na spec 004).
- Card perto do topo ou da base da tela: o card desce ou sobe para caber no monitor, sempre ao lado do notch.
- Perto do canto: o notch vertical nunca passa da área útil.

## Requisitos *(obrigatório)*

- **FR-001**: O notch DEVE poder grudar nas bordas esquerda e direita da área útil, além do topo e da base, pela mesma distância de encaixe.
- **FR-002**: Nas laterais, a Pílula DEVE ficar vertical: a largura e a altura trocam de lugar, e os anéis ficam empilhados de cima para baixo.
- **FR-003**: Nas laterais, a Gota, o Furo, o Dividido e o Líquido DEVEM aparecer como Pílula; o Cartão DEVE aparecer como Cartão, sem girar. A forma escolhida não muda nas preferências.
- **FR-004**: A lateral e a altura DEVEM ser guardadas e voltar ao reabrir o app.
- **FR-005**: O card de detalhes DEVE abrir ao lado do notch, para dentro da tela, dentro do monitor, sem mover o notch.
- **FR-006**: Nas laterais, o redimensionar DEVE ser pelas pontas de cima e de baixo, com o cursor vertical.
- **FR-007**: No modo escondido, o traço DEVE ficar na borda lateral, vertical, com o mesmo comprimento relativo e a mesma espessura do traço do topo; a área que chama o notch é a do traço.
- **FR-008**: O Deslizar DEVE sair e entrar pela lateral, e o Zoom crescer a partir do meio da borda lateral.
- **FR-009**: No modo escondido, soltar o notch DEVE grudar na borda mais próxima entre as quatro.
- **FR-010**: Fora do notch desenhado, os cliques DEVEM passar para o que está atrás, como no topo (spec 004).
- **FR-011**: Textos dentro da Pílula vertical DEVEM ficar na vertical para caber.
- **FR-012**: A versão DEVE ser 0.14.0.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: No Windows do Rodrigo, o notch gruda nas duas laterais e volta ao topo, sem piscar em outro lugar.
- **SC-002**: O card abre ao lado, inteiro na tela, nas duas laterais.
- **SC-003**: O modo escondido funciona nas laterais com os cinco efeitos.

## Premissas

- O encaixe usa a mesma distância do tema (`snapDistance`) para as quatro bordas.
- Na lateral, a ordem dos anéis é a mesma da horizontal, de cima para baixo.

## Fora de escopo

- A versão vertical da Gota, do Furo, do Dividido e do Líquido (spec seguinte, se o Rodrigo aprovar o formato).
- Escolher a borda pelas Configurações (continua pelo arraste).
