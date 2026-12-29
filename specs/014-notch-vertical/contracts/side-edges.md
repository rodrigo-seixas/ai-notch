# Contrato: bordas laterais

## Preferências

`visibility.edge`: `"top" | "bottom" | "left" | "right" | "free"`. Valor desconhecido continua caindo no padrão (`free`).

## Estado do notch (`get_notch_state`, `notch://state-changed`)

- `visibility.edge` pode ser `"left"` ou `"right"`.
- `pill`: já vertical nas laterais (largura menor que a altura na Pílula).
- `shape`: forma efetiva; nas laterais, só `pill` ou `card`.
- `card.side`: `"below" | "above" | "left" | "right"`. `left` e `right` dizem de que lado da Pílula o card abriu.

## Classes do frontend

- `notch-frame--side` nas duas laterais, mais `notch-frame--left` ou `notch-frame--right`.

## Variáveis CSS do traço

- `--notch-strip-left`, `--notch-strip-width`: no topo e na base, como antes.
- `--notch-strip-top`, `--notch-strip-height`: nas laterais, a posição e o comprimento verticais (mesma conta de `strip_region`).
