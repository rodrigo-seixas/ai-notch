# Contrato: seção `visibility` do tema (mudanças da 004b)

Base: [contracts/theme-visibility.md da spec 004](../../004-visibilidade-notch/contracts/theme-visibility.md).

```json
"visibility": {
  "stripThickness": 5,
  "stripLength": 0.5,
  "stripColor": "#000000B3",
  "stripBorderColor": "#FFFFFF66",
  "revealDelayMs": 150,
  "hideDelayMs": 600,
  "snapDistance": 24,
  "effect": "fade",
  "effectMs": 320
}
```

## Variáveis CSS

| Campo | Variável |
|---|---|
| `stripThickness × scale`, limitado a 8 px físicos | `--notch-strip-thickness` |
| `stripLength × largura da pílula` | `--notch-strip-width` (nova) |
| `stripBorderColor` | `--notch-strip-border` (nova) |

## Classes do frame

`notch-frame--zoom` e `notch-frame--blur` são alternativas a `notch-frame--slide`: só uma vale por vez, conforme o efeito escolhido. `notch-frame--bottom` define a origem do Zoom.
