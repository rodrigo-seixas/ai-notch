# Modelo de dados: Consumo do Claude no notch

## Login do Claude (`ClaudeLogin`, só em memória)

Lido de `credentials.json` do Claude Code a cada tentativa e descartado depois ([formato](contracts/claude-usage.md#credencial)).

| Campo | Origem | Regra |
|---|---|---|
| `access_token` | `claudeAiOauth.accessToken` | começa com `sk-ant-oat`; nunca sai do Rust, nunca vai para log, `Debug` ou erro (o tipo não implementa `Debug` nem `Serialize`) |
| `expires_at` | `claudeAiOauth.expiresAt` (ms) | precisa estar pelo menos 60 s no futuro |
| `plan` | `claudeAiOauth.subscriptionType` | opcional; vira "Plano Max", "Plano Pro"; valor desconhecido vira "Plano {valor com inicial maiúscula}", limitado a 20 caracteres alfanuméricos |

`refreshToken` e `scopes` são ignorados (nunca lidos para uso).

Resultado da leitura: `Ok(ClaudeLogin)`, `Missing` (arquivo ou `claudeAiOauth` ausente → `none`), `Expired`, `WrongIssuer` (→ `needsAuth`), `Unreadable` (JSON inválido ou arquivo em escrita → conta como falha transitória, não `needsAuth`).

## Janela de limite (`UsageWindow`)

| Campo | Tipo | Regra |
|---|---|---|
| `id` | texto | `five_hour`, `seven_day`, `seven_day_opus`... (chave da resposta) |
| `label` | texto | nome em português ([R9](research.md#r9-interpretação-da-resposta)) |
| `percent` | número | valor informado, com uma casa; o anel limita a 0–100, o texto mostra o valor |
| `resets_at` | ms desde 1970 ou nulo | nulo = "reinício não informado" |

Ordem no card: 5 horas, semana, semanas por modelo em ordem alfabética.

## Leitura (`Reading`)

`windows: Vec<UsageWindow>`, `plan: Option<String>`, `fetched_at: ms`. A janela do anel é `five_hour`; sem ela, `seven_day`; sem as duas, a primeira da lista.

## Estado do provedor (`ProviderStatus`)

`ok | stale | needsAuth | backoff | error | none`, mais `reason` para `none` (`notConnected` ou `nothingMeasured`) e `retry_at` para `backoff`.

### Máquina (`ProviderMachine`, pura, relógio injetado)

Entradas: `tick(now)`, `finish(now, Outcome)`. `Outcome`: `Read(Reading)`, `NoLogin`, `AuthFailed` (expirado, emissor errado, 401, 403), `RateLimited(retry_after: Option<Duração>)`, `Failed` (rede, tempo esgotado, 5xx, resposta ilegível, arquivo em escrita), `NothingMeasured`.

| De qualquer estado, ao receber | Vai para | Guarda |
|---|---|---|
| `Read` | `ok` | leitura, `last_attempt` |
| `NothingMeasured` | `none (nothingMeasured)` | `last_attempt`; apaga leitura guardada |
| `NoLogin` | `none (notConnected)` | apaga leitura guardada |
| `AuthFailed` | `needsAuth` | `last_attempt`; mantém a leitura, que o retrato mostra esmaecida, com `expired` nas janelas cujo reinício já passou (v0.3.1) |
| `RateLimited` | `backoff` | `retry_at = max(now + retry_after ou 15 min, now + 5 min)` |
| `Failed` com leitura | `stale` | `last_attempt` |
| `Failed` sem leitura | `error` | `last_attempt` |

Envelhecimento: em `ok`, se `now - fetched_at > 15 min`, o retrato sai como `stale` (sem mudar a leitura). `backoff` termina quando `now >= retry_at`.

Quando tentar (`should_attempt(now)`): `now >= last_attempt + 5 min` e (sem `retry_at` ou `now >= retry_at`). Em `none (notConnected)` a tentativa só relê o arquivo, sem rede.

## Arquivo `providers/claude.json` (na pasta de dados do app)

```json
{
  "version": 1,
  "lastAttempt": 1767000000000,
  "retryAt": null,
  "reading": {
    "fetchedAt": 1767000000000,
    "plan": "Plano Max",
    "windows": [{ "id": "five_hour", "label": "Sessão atual (5 h)", "percent": 37.0, "resetsAt": 1767010000000 }]
  }
}
```

Sem token, e-mail ou identificador de conta. Gravação atômica (arquivo temporário + renomear). Arquivo ilegível: ignorado e regravado na próxima leitura.

## Tema: seção `usage` (opcional)

Ver [contrato](contracts/theme-usage.md). Campos: `colors.normal`, `colors.warning`, `colors.critical`, `colors.track`, `staleOpacity` (0,2–1), `warningAt` e `criticalAt` (1–100, `warningAt < criticalAt`), `ringWidth` (1–8), `card` (`background`, `text`, `muted`, `width` 200–480, `cornerRadius` 0–24).
