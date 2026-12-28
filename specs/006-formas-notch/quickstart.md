# Quickstart: validar as formas do notch

Pré-requisito: o instalador do CI do PR (artefato `instalador-nsis`), com o SHA256 conferido.

## Cenário A: Cartão (PR 1)

1. Em Configurações → Aparência, escolha Cartão. O notch vira cartão em menos de 1 s, no mesmo lugar.
2. Com Claude e Codex, cada linha mostra o anel, o nome, o percentual e "reinicia HH:MM".
3. Passe o mouse sobre a linha do Codex: abre o card do Codex.
4. Clique num ponto transparente logo ao lado de um canto do cartão: o clique chega à janela de trás.
5. Repita no modo escondido, no topo e na base, com Fade e Zoom.
6. Feche e abra o app: continua em Cartão. Volte para Pílula: tudo como na v0.7.1.
7. Repita os itens 1 e 2 com a escala do Windows em 150%.

## Cenário B: Gota (PR 2)

1. Encoste o notch no topo e escolha Gota. A parte larga fica colada na borda, e a ponta aponta para baixo.
2. Leve para a base: o desenho fica espelhado.
3. Solte o notch longe das bordas: ele vira pílula. Encoste de novo: volta a ser gota.
4. Clique ao lado da ponta da gota, dentro do retângulo da janela: o clique chega à janela de trás.
5. Repita no modo escondido, com os quatro efeitos, e com o card aberto.

## Medição (os dois PRs)

Com o notch parado por um minuto, a CPU fica abaixo de 1%, e a memória no patamar medido na v0.7.1 (SC-005).
