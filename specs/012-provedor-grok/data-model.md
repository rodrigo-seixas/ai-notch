# Modelo de dados: Consumo do Grok no notch

Sem entidade nova. O Grok usa as da spec 003 e da spec 005.

- **ProviderSnapshot** (`contracts/provider-snapshot.md` da spec 005): `provider` ganha o valor `"grok"`. A ordem é Claude, Codex, Grok.
- **UsageWindow**: uma só, `id: "period"`, `label` "Semana" (ou "Mês", ou pela duração), `percent` de 0 a 100, `resetsAt` = fim do período.
- **Reading.plan**: "Plano SuperGrok" ou "Plano SuperGrok Heavy".
- **Estado guardado**: `providers/grok.json`, no mesmo formato dos outros. Log: `grok-tentativas.log`, com `<tipo> motivo=<código>`.
