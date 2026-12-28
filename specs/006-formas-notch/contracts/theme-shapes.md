# Contrato: forma no tema (spec 006)

```json
"shape": "card",
"shapes": {
  "card": { "width": 280, "rowHeight": 32, "padding": 8, "cornerRadius": 12 },
  "drop": { "width": 96, "widthTwo": 152, "height": 40, "shoulderRadius": 10 }
}
```

- `shape` e `shapes` são opcionais. Os campos, os padrões e as faixas estão em [data-model.md](../data-model.md).
- `size` e `cornerRadius` do tema continuam valendo para a Pílula.

## Variáveis CSS (de `themeToCss.ts`)

| Variável | Origem |
|---|---|
| `--notch-card-row-height` | `shapes.card.rowHeight × escala` |
| `--notch-card-padding` | `shapes.card.padding × escala` |
| `--notch-card-radius` | `shapes.card.cornerRadius × escala` |

A Gota não usa variável para o desenho: o caminho do SVG já sai em px (`shapePath.ts`). Ela usa duas variáveis de CSS: `--notch-drop-shoulder` (o raio dos ombros na escala, para afastar o conteúdo dos ombros) e `--notch-drop-shadow` (a sombra do tema como `drop-shadow(...)`, porque o SVG não tem `box-shadow`).

## Classes

- `.notch-frame--shape-pill`, `--shape-card` e `--shape-drop` no quadro, a partir de `NotchState.shape`.
