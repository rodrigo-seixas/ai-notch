# Contrato: o que o app lê do Claude

Formato levantado em [pesquisa-provedor.md](../pesquisa-provedor.md). Endpoint interno: qualquer mudança afeta só `src-tauri/src/claude/response.rs` e `credentials.rs`.

## Credencial

Caminho: `%CLAUDE_CONFIG_DIR%\.credentials.json`, se a variável existir; senão `%USERPROFILE%\.claude\.credentials.json`. Só leitura. Exemplo sintético (fixture `tests/fixtures/claude/credentials.sample.json`):

```json
{
  "claudeAiOauth": {
    "accessToken": "sk-ant-oat01-FIXTURE-NAO-E-UM-TOKEN-REAL",
    "refreshToken": "sk-ant-ort01-FIXTURE",
    "expiresAt": 4102444800000,
    "scopes": ["user:inference", "user:profile"],
    "subscriptionType": "max"
  }
}
```

## Requisição

```text
GET https://api.anthropic.com/api/oauth/usage
Authorization: Bearer {accessToken}
anthropic-beta: oauth-2025-04-20
User-Agent: ai-notch/{versão}
```

Sem redirecionamento; tempo limite 15 s.

## Resposta 200 (exemplo sintético)

```json
{
  "five_hour": { "utilization": 37.0, "resets_at": "2026-12-27T17:30:00Z" },
  "seven_day": { "utilization": 12.0, "resets_at": "2026-12-29T09:00:00Z" },
  "seven_day_opus": { "utilization": 4.0, "resets_at": "2026-12-29T09:00:00Z" },
  "seven_day_sonnet": null,
  "extra_usage": { "is_enabled": false }
}
```

## Mapeamento de respostas

| Resposta | Resultado |
|---|---|
| 200 com pelo menos uma janela | `Read` |
| 200 sem nenhuma janela com `utilization` | `NothingMeasured` |
| 200 que não é JSON ou sem objeto | `Failed` |
| 401, 403 | `AuthFailed` |
| 429 | `RateLimited(Retry-After)`; `Retry-After` em segundos ou HTTP-date; ausente ou inválido = 15 min |
| 3xx, 5xx, outros | `Failed` |
| tempo esgotado, DNS, conexão recusada, TLS | `Failed` |

O corpo de respostas de erro nunca é registrado (pode ecoar dados da conta); o log guarda só o código HTTP e o horário.
