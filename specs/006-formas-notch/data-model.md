# Modelo de Dados: spec 006

Só as mudanças sobre as specs [002](../002-notch-base/contracts/theme-format.md), 004 e 004b.

## Forma

| Valor | Nome na tela | Observação |
|---|---|---|
| `pill` | Pílula | Padrão; igual à de hoje |
| `card` | Cartão | Uma linha por IA |
| `drop` | Gota | Só encostada no topo ou na base; solta, vira `pill` |

## Tema

| Campo | Tipo | Padrão | Faixa | Observação |
|---|---|---|---|---|
| `shape` | `pill` \| `card` \| `drop` | `pill` | — | Antes só aceitava `pill`; outro valor deixa o tema inválido (`Field("shape")`) |
| `shapes.card.width` | número (px) | 280 | 160–600 | Largura do Cartão |
| `shapes.card.rowHeight` | número (px) | 32 | 20–64 | Altura de cada linha |
| `shapes.card.padding` | número (px) | 8 | 0–24 | Acima da primeira linha e abaixo da última |
| `shapes.card.cornerRadius` | número (px) | 12 | 0–24, até metade da altura do Cartão com 1 linha | Cantos pouco arredondados |
| `shapes.drop.width` | número (px) | 96 | 48–300 | Corpo com 1 IA (ou 3 ou mais) |
| `shapes.drop.widthTwo` | número (px) | 152 | `width`–400 | Corpo com 2 IAs |
| `shapes.drop.height` | número (px) | 40 | 24–120 | Altura total, da borda até a ponta |
| `shapes.drop.shoulderRadius` | número (px) | 10 | 0–24 | Ombros côncavos junto da borda |

Medidas em px lógicos na escala 1, multiplicadas pela escala do notch. Sem a seção `shapes`, ou sem um campo, vale o padrão. Fora da faixa, ou fora das regras cruzadas de [research.md R7](research.md#r7-regras-cruzadas-do-tema), o tema é inválido, com a chave do campo no aviso.

## Preferências (`preferences.json`)

| Campo | Tipo | Padrão | Regra |
|---|---|---|---|
| `shape` | `pill` \| `card` \| `drop` ou ausente | ausente | Leitura tolerante: valor desconhecido = sem escolha (vale o tema), sem zerar o resto |

## Estado do notch (`NotchState`)

- `shape`: a forma efetiva (research.md R1).
- `rows`: as IAs que o notch mostra, de 1 a 4, contadas pelo Rust (research.md R4).
- `layout`: ganha o tamanho da forma efetiva. Os campos atuais continuam com o mesmo sentido.
  - `pill` é o retângulo da forma; na Gota, inclui os ombros (largura `w + 2f`).
  - A janela fechada tem no mínimo `200 × escala + 2 × margem` de largura (research.md R8).
