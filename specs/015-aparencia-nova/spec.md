# Especificação da Feature: Tamanhos padronizados e nova tela de Aparência

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-29

**Status**: Rascunho

**Entrada**: descrição do usuário (Rodrigo, 29/12/2026, 18:14): "Ao utilizar a Forma 'Furo na tela' no tamanho 100%, perceba que existe uma diferença de tamanho entre os números percentuais, além do fato de que os ícones ficam quase que impossíveis de identificar. Os tamanhos de fontes e ícones precisam ser sempre padronizados. O que pode variar é o tamanho do notch e os anéis de consumo. A única forma que mostra o ícone do AI Notch é a forma pílula. Como todos os demais não apresentam, remova deste também. O menu de aparência deverá passar por uma transformação grande e deverá assumir um layout muito mais próximo do que o da imagem anexa."

## Contexto

No Furo na tela, o percentual é desenhado dentro do anel e encolhe quando o anel da semana aparece e quando o número tem quatro caracteres; o ícone da IA fica num selo pequeno demais. A tela de Aparência é uma lista de rádios, sem mostrar como o notch vai ficar. O Rodrigo mandou uma imagem de referência com pré-visualização ao vivo, cartões de forma, controles segmentados, sliders e rodapé fixo.

## Esclarecimentos

### Sessão 2026-12-29

- P: O que pode variar de tamanho? → R: Só o notch e os anéis. Fonte e ícone são sempre os mesmos em todas as formas (Rodrigo).
- P: Como o Furo cabe a fonte padrão? → R: proposta do Claude, implementada enquanto o Rodrigo decide no card: o círculo cresce (44 → 64 px em 100%). A alternativa é cada furo virar cápsula, como a Pílula.
- P: O que entra no redesenho? → R (proposta do Claude, enviada ao Rodrigo): pré-visualização ao vivo com "Testar animação"; formas em cartões 3×2 com desenho; anel da semana e modo em controles segmentados; efeitos em pílulas; opacidade e tamanho em sliders (tamanho também com −, + e Padrão); rodapé fixo com "Alterações pendentes", "Descartar" (desfaz e continua aberta) e "Salvar alterações"; o estilo vale para a janela toda.

## Cenários de Usuário e Testes *(obrigatório)*

### História 1 - Ler qualquer forma do mesmo jeito (P1)

1. **Dado** qualquer forma em 100%, **Quando** o notch mostra os percentuais, **Então** todos têm o mesmo tamanho de fonte, com ou sem o anel da semana, com 2, 3 ou 4 caracteres.
2. **Dado** qualquer forma em 100%, **Quando** o notch mostra os ícones das IAs, **Então** todos têm 13 px.
3. **Dado** a Pílula, **Quando** o notch aparece, **Então** não há o ícone do AI Notch.

### História 2 - Ver o notch enquanto configuro (P1)

1. **Dado** a Aparência aberta, **Quando** troco a forma, o anel, o efeito, a opacidade ou o tamanho, **Então** a pré-visualização mostra o notch com os meus dados e a mudança na hora.
2. **Dado** a pré-visualização, **Quando** clico em "Testar animação", **Então** o notch some e volta com o efeito escolhido.
3. **Dado** mudanças não salvas, **Quando** olho o rodapé, **Então** vejo "Alterações pendentes"; **Quando** clico em "Descartar", **Então** tudo volta e a janela continua aberta.

## Requisitos *(obrigatório)*

- **FR-001**: O percentual DEVE ter o mesmo tamanho de fonte (a do tema) em todas as formas, com ou sem o anel da semana.
- **FR-002**: O ícone de cada IA DEVE ter o mesmo tamanho em todas as formas (13 px no padrão em 100%).
- **FR-003**: Só o nome "AI Notch" aparece sem IA; o ícone do app sai da Pílula e das outras formas (fica só no Furo vazio, que não cabe o nome).
- **FR-004**: A Aparência DEVE ter a pré-visualização ao vivo com "Testar animação" e a legenda das escolhas.
- **FR-005**: As formas DEVEM ser escolhidas em cartões com o desenho de cada uma.
- **FR-006**: Anel da semana e modo DEVEM ser controles segmentados; efeitos, pílulas; opacidade e tamanho, sliders.
- **FR-007**: O rodapé DEVE mostrar "Alterações pendentes", "Descartar" e "Salvar alterações"; Descartar desfaz sem fechar; Esc e o X desfazem e fecham, como antes.
- **FR-008**: Os controles DEVEM continuar acessíveis por teclado e leitor de tela.
- **FR-009**: O tema DEVE ser recusado quando a forma não couber o anel com o da semana (linha do Cartão) ou o percentual do Furo; a linha padrão do Cartão passa a 34 px.
- **FR-010**: A tela de Configurações abre com 900 × 700 e redimensionável (substitui o FR-001 da spec 008), sem passar da área de trabalho do monitor.
- **FR-011**: No alto contraste do Windows, a opção escolhida DEVE continuar visível.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: No Windows do Rodrigo, os percentuais e os ícones têm o mesmo tamanho em todas as formas.
- **SC-002**: O Rodrigo aprova a nova Aparência comparando com a imagem de referência.

## Fora de escopo

- Novas opções de aparência (o redesenho só reorganiza as que existem).
