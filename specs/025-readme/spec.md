# Spec 025: README com demonstração

**Entrada**: issue [#43](https://github.com/rodrigo-seixas/ai-notch/issues/43), da versão 1.1.0. Pedido do Rodrigo em 02/01/2027: um README mais atual e chamativo, com vídeo e informações sobre o produto.

## Requisitos

- **FR-001**: A primeira tela do README DEVE dizer o que o app faz, mostrá-lo funcionando e ter o botão de download.
- **FR-002**: O README DEVE listar as IAs compatíveis e o que cada uma precisa.
- **FR-003**: As demonstrações usam só dados de exemplo, e o README diz isso. Imagens têm texto alternativo.
- **FR-004**: As âncoras usadas pelas notas da release e pela tela Sobre continuam valendo (teste em `scripts/release-notes.test.mjs`).
- **FR-005**: A política de privacidade DEVE acompanhar as mudanças da 1.1.0.

## Como a demonstração foi feita

GIF em vez de vídeo: o GitHub o toca sozinho dentro do README. Foi gravado no Chromium com a interface compilada do app, as medidas calculadas pelo Rust e consumo fictício. A fonte é a Inter, porque a do Windows não existe no ambiente de gravação.

## Critério de Sucesso

- **SC-001**: O Rodrigo aprova o texto e o GIF no PR.
