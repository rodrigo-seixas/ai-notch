# Contrato: comandos da forma (spec 006)

| Comando | Janela | Entrada | Saída |
|---|---|---|---|
| `set_shape` | Configurações | `{ shape: "pill" \| "card" \| "drop" }` | `SettingsView` com `appearance.shape` novo |

- `SettingsView.appearance` ganha:
  - `shape`: a forma escolhida, ou a do tema;
  - `shapes`: a lista `[{ id, name }]` na ordem Pílula, Cartão, Gota.
- Não há comando para o número de IAs: o Rust conta e manda em `NotchState.rows` (research.md R4).
- `appearance` também ganha `shapeHint`: `true` quando a forma escolhida é Gota e o notch está solto, para a tela mostrar o aviso da história 1.
- Trocar a forma com o card de detalhes aberto fecha o card (spec, casos de borda).
- O evento de mudança de estado que o notch já escuta leva a forma nova, e a janela é redimensionada antes do próximo quadro.
