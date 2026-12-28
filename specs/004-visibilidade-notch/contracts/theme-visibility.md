# Contrato: seção `visibility` do tema

Opcional. Regras de cada campo em [data-model.md](../data-model.md#seção-visibility-do-tema-opcional).

```json
"visibility": {
  "stripThickness": 3,
  "stripColor": "#000000B3",
  "revealDelayMs": 150,
  "hideDelayMs": 600,
  "snapDistance": 24,
  "effect": "fade",
  "effectMs": 180
}
```

## Variáveis CSS novas

| Campo | Variável |
|---|---|
| `stripThickness × scale`, limitado a 5 px físicos | `--notch-strip-thickness` |
| `stripColor` | `--notch-strip-color` |
| `effectMs` (resolvido) | `--notch-reveal-duration` |
| opacidade em repouso (resolvida) | `--notch-rest-opacity` |
