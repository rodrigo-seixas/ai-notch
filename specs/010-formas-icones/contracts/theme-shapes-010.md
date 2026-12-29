# Contrato: medidas das formas no tema (spec 010)

Acréscimos à seção `shapes` e a `size` do tema ([spec 006](../../006-formas-notch/contracts/theme-shapes.md)). Todo campo é opcional; ausente, vale o padrão. Medidas em px lógicos na escala 1.

| Campo | Padrão | Faixa | Regra cruzada |
|---|---|---|---|
| `shape` | `"pill"` | `pill`, `card`, `drop`, `punch`, `split`, `liquid` | |
| `size.widthThree` | `size.width + 80` | `size.width` a 800 | Largura da Pílula com 3 IAs |
| `shapes.drop.widthThree` | `widthTwo + 1,7 × (widthTwo − width)` | `widthTwo` a 500 | Corpo da Gota com 3 IAs |
| `shapes.punch.size` | 44 | 24 a 120 | ≥ anel (1,6 × fonte) + 8 |
| `shapes.punch.gap` | 12 | 2 a 48 | |
| `shapes.split.size` | 104 | 48 a 300 | ≥ 4 × fonte |
| `shapes.split.gap` | 12 | 2 a 48 | |
| `shapes.liquid.size` | 96 | 48 a 300 | ≥ 4 × fonte |
| `shapes.liquid.gap` | 6 | 0 a 24 | |

Um valor fora da faixa invalida o tema, com o campo citado no aviso, como nas outras seções.

## Estado enviado ao frontend

`shape` aceita os três valores novos. As partes não vão no estado: o frontend faz a mesma conta do Rust a partir da largura da forma e do `gap` do tema ([research.md](../research.md) R1), conferida pela tabela `tests/fixtures/shape-parts-cases.json`.
