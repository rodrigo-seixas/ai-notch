# Contrato: o que o AI Notch envia e lê do `grok agent stdio`

O AI Notch abre `grok agent stdio` escondido, sem janela e sem saída de erro, e encerra o processo depois da resposta ou em 20 s.

## Envia (uma linha JSON por pedido)

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":1,"clientCapabilities":{"fs":{"readTextFile":false,"writeTextFile":false},"terminal":false}}}
{"jsonrpc":"2.0","id":2,"method":"_x.ai/billing","params":{}}
```

Nenhum outro método. Sem `session/new` e sem `session/prompt`: nada vai ao modelo.

## Lê da resposta de `_x.ai/billing`

| Campo | Uso |
|---|---|
| `result.config.creditUsagePercent` | percentual usado (limitado a 100; negativo ou não numérico é falha) |
| `result.config.currentPeriod.type` | nome da janela (`WEEKLY` → "Semana", `MONTHLY` → "Mês") |
| `result.config.currentPeriod.start` / `.end` | duração da janela e reinício |
| `result.config.billingPeriodStart` / `End` | reserva, quando não há `currentPeriod` |
| `result.config.monthlyLimit.val` e `usage.totalUsed.val` | formato antigo |
| `result.subscription_tier` ou `subscriptionTier` | plano |

Todo o resto é ignorado. Mensagens de erro do CLI nunca saem do módulo: só a classe (login, limite, falha).
