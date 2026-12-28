# Modelo de dados: Notch escondido que aparece ao passar o mouse

## Preferências de visibilidade (`preferences.json` → `visibility`)

| Campo | Tipo | Padrão | Regra |
|---|---|---|---|
| `mode` | `"always" \| "hover"` | `"always"` | FR-001 |
| `edge` | `"top" \| "bottom" \| "free"` | `"free"` | `free` só no modo `always`; ao ligar `hover`, vira a borda mais próxima (FR-010) |
| `effect` | `"none" \| "fade" \| "slide"` \| nulo | nulo (usa o tema) | FR-013 |
| `restOpacity` | número \| nulo | nulo (usa `theme.opacity`) | 0,3 a 1,0 em passos de 0,1; fora disso, arredonda e limita (FR-015) |

Preferências sem `visibility` (versões até 0.4.x) valem como os padrões. Campo desconhecido continua preservado (spec 002).

## Seção `visibility` do tema (opcional)

| Campo | Tipo | Padrão | Faixa |
|---|---|---|---|
| `stripThickness` | número (px lógicos) | 3 | 1 a 6 |
| `stripColor` | cor `#RRGGBB` ou `#RRGGBBAA` | `#000000B3` | — |
| `revealDelayMs` | inteiro | 150 | 0 a 1000 |
| `hideDelayMs` | inteiro | 600 | 100 a 5000 |
| `snapDistance` | número (px lógicos) | 24 | 0 a 96 |
| `effect` | `"none" \| "fade" \| "slide"` | `"fade"` | — |
| `effectMs` | inteiro | 180 | 0 a 1000 |

Tema sem a seção usa os padrões. Valor fora da faixa torna o tema inválido, como nas outras seções (spec 002, FR-014).

## Estado do notch (`NotchState`, spec 002) ganha

| Campo | Tipo | Uso |
|---|---|---|
| `visibility` | `{ mode, edge, effect, effectMs, restOpacity, revealDelayMs, hideDelayMs, strip: { thickness, color } }` | valores já resolvidos (preferência sobre tema) |
| `revealed` | booleano | a região está aberta (notch inteiro) |
| `strip` | `{ x, y, width, height }` (px lógicos na janela) | onde desenhar o traço e a área de hover |

## Máquina de aparecer (`reveal.ts`)

Estados `hidden`, `arming`, `showing`, `shown`, `leaving`, `hiding` (research.md R4). No modo `always`, fica sempre em `shown`.
