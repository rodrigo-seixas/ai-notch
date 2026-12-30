# Especificação da Feature: IAs escolhidas no notch, todas as formas na lateral e Aparência reorganizada

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-30

**Status**: Rascunho

**Entrada**: descrição do usuário (Rodrigo, 30/12/2026, 14:44): "O Notch deve permitir selecionar quantos provedores serão exibidos, em que ordem e quais deles serão exibidos. O menu de configurações está centralizado ao invés de estar no canto esquerdo. A tela de configuração da aparência deverá ser reorganizada de acordo com a segunda imagem, com a ressalva de que os textos abaixo da animação ao vivo não serão mais necessários. As outras formas que não estavam sendo permitidas na lateral da tela devem passar a ser permitidas."

## Contexto

Hoje o notch mostra toda IA que tem algo a mostrar, numa ordem fixa (Claude, Codex, Grok). Nas laterais (spec 014), só a Pílula e o Cartão aparecem; as outras formas viram Pílula. No Windows, os itens do menu das Configurações aparecem centralizados. A referência nova (`referencia-aparencia.png`) junta forma e efeito num cartão, anel e modo em outro, e os sliders no último.

## Esclarecimentos

### Sessão 2026-12-30

- P: Como o usuário escolhe "quantos"? → R (leitura do Claude, enviada ao Rodrigo): quantos = quantas IAs estão ligadas na lista. Não há um número separado.
- P: Onde fica a escolha? → R (proposta do Claude): na seção Provedores, num cartão "No notch", com uma caixa para ligar e desligar e setas para subir e descer cada IA.
- P: Pode desligar todas? → R (proposta do Claude): não; pelo menos uma fica ligada. Uma IA ligada só aparece quando tem algo a mostrar, como antes.
- P: Como as formas ficam na lateral? → R (proposta do Claude): em pé. A Gota fica com os ombros na borda da tela; o Furo, o Dividido e o Líquido empilham as partes de cima para baixo. O Cartão continua sem girar.

## Cenários de Usuário e Testes *(obrigatório)*

### História 1 - Escolher as IAs do notch (P1)

1. **Dado** a seção Provedores, **Quando** o usuário desliga o Codex, **Então** o Codex sai do notch na hora e o notch encolhe.
2. **Dado** a lista, **Quando** o usuário sobe o Grok para o primeiro lugar, **Então** o Grok passa a ser o primeiro anel do notch, em todas as formas.
3. **Dado** uma IA ligada, **Quando** é a última ligada, **Então** ela não pode ser desligada e a tela diz por quê.
4. **Dado** uma mudança na lista, **Quando** o usuário clica em Descartar, **Então** a lista volta a como estava.

### História 2 - Usar qualquer forma na lateral (P1)

1. **Dado** a Gota, o Furo, o Dividido ou o Líquido, **Quando** o notch encosta na esquerda ou na direita, **Então** a forma aparece em pé, com o lado da tela reto, e os cliques fora dela passam.

### História 3 - Tela de Configurações arrumada (P2)

1. **Dado** o menu lateral, **Quando** a tela abre, **Então** os itens ficam alinhados à esquerda.
2. **Dado** a Aparência, **Quando** a tela abre, **Então** vêm a pré-visualização (sem a legenda embaixo), o cartão com forma e efeito, o cartão com anel da semana e modo, e o cartão com opacidade e tamanho.

## Requisitos *(obrigatório)*

- **FR-001**: O usuário DEVE poder ligar e desligar cada IA no notch; o número de IAs mostradas é o de IAs ligadas que têm algo a mostrar.
- **FR-002**: O usuário DEVE poder mudar a ordem das IAs; a ordem vale no notch, nas formas com partes e no Cartão.
- **FR-003**: Pelo menos uma IA DEVE ficar ligada.
- **FR-004**: O menu lateral das Configurações DEVE ficar alinhado à esquerda.
- **FR-005**: A Aparência DEVE seguir a ordem da referência, sem a legenda da pré-visualização.
- **FR-006**: Gota, Furo, Dividido e Líquido DEVEM aparecer em pé nas laterais, com a região de clique da forma em pé.
- **FR-007**: Descartar, Esc e X DEVEM desfazer também a lista de IAs.
- **FR-008**: A escolha DEVE ser salva nas preferências, e uma preferência estranha ou de versão futura não pode quebrar o app.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: O Rodrigo escolhe quais IAs aparecem e a ordem sem reiniciar o app.
- **SC-002**: O Rodrigo vê as seis formas nas laterais no Windows.
- **SC-003**: A tela de Configurações bate com a referência.

## Fora de escopo

- Arrastar para reordenar (as setas cobrem o teclado e o mouse).
- Copilot na lista (ainda não é lido).
