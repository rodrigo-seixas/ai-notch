# Contrato: anel da semana

## Retrato do provedor (`provider://changed`)

Campo novo, opcional no frontend: `outerRing: { label, percent, expired } | null`. Presente só quando o anel principal é a sessão e há a semana.

## Estado do notch (`get_notch_state`)

Campo novo: `weekRing: "solid" | "dotted"`.

## Configurações

- `SettingsView.appearance.weekRing: "solid" | "dotted"`.
- Comando `set_week_ring({ style })` devolve o `SettingsView` novo e reenvia o estado do notch.
- Preferência gravada: `"weekRing": "dotted"` (ausente = contínuo).
