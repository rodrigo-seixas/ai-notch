# Contrato: seção `usage` do tema

Aditiva ao [formato do tema versão 1](../../002-notch-base/contracts/theme-format.md): temas sem a seção continuam válidos e usam os valores do tema padrão. Seção presente com valor inválido: o tema todo é inválido (mesma regra da spec 002).

## Valores do tema padrão

```json
"usage": {
  "colors": { "normal": "#4ADE80", "warning": "#FBBF24", "critical": "#F87171", "track": "#FFFFFF26" },
  "staleOpacity": 0.45,
  "warningAt": 70,
  "criticalAt": 90,
  "ringWidth": 3.6,
  "disconnectedHideSeconds": 180,
  "card": { "background": "#111111F7", "text": "#F5F5F5", "muted": "#A3A3A3", "width": 336, "cornerRadius": 14.4 }
}
```

## Validação

- Cores no formato `#RRGGBB` ou `#RRGGBBAA`.
- `warningAt` e `criticalAt` entre 1 e 100, com `warningAt < criticalAt`.
- `staleOpacity` entre 0,2 e 1; `ringWidth` entre 1 e 8; `card.width` entre 200 e 480; `card.cornerRadius` entre 0 e 24. `disconnectedHideSeconds` (spec 011, opcional) entre 0 e 3600: quanto tempo a IA sem login fica no notch como "!" antes de sumir; ausente vale 180. `card.width` é a largura máxima: o card nunca fica mais largo que a janela fechada do notch, para a janela só crescer para baixo ao abrir (research.md R11).
- Contraste: `normal`, `warning` e `critical` contra `colors.background` do notch, pelo menos 3:1; `card.text` contra `card.background`, pelo menos 4,5:1; `card.muted` contra `card.background`, pelo menos 4,5:1. Abaixo disso: tema aplicado e aviso de contraste baixo (spec 002, FR-015).

## Variáveis CSS

| Campo | Variável |
|---|---|
| `colors.normal` / `warning` / `critical` / `track` | `--ring-normal` / `--ring-warning` / `--ring-critical` / `--ring-track` |
| `staleOpacity` | `--ring-stale-opacity` |
| `ringWidth × scale` | `--ring-width` |
| `card.background` / `text` / `muted` | `--card-bg` / `--card-fg` / `--card-muted` |
| menor entre `card.width × scale` e a largura da janela fechada (aberto: a largura decidida pelo Rust) / `cornerRadius × scale` | `--card-width` / `--card-radius` |

`warningAt` e `criticalAt` não viram CSS: o frontend lê os limites de `theme.usage` (que já chega no `NotchState`) e escolhe a variável da faixa.
