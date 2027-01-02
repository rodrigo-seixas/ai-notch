# Contrato: `agy usage --json`

Fonte: Antigravity CLI 1.6.7, plano Free, Windows do Rodrigo (01/01/2027), e o [PR do t3code](https://github.com/pingdotgg/t3code/pull/47750). Valores abaixo são sintéticos.

## Comando

`agy usage --json`, escondido, sem entrada. Só leitura; não roda o modelo.

## Saída (conferida no PowerShell, fora do agente)

```json
{
  "status": "SUCCESS",
  "command": {
    "name": "usage",
    "data": {
      "description": "Within each group, models share a weekly limit. ...",
      "groups": [
        {
          "name": "Gemini Models",
          "description": "Models within this group: Gemini Helium, Gemini Hydrogen",
          "buckets": [
            {
              "id": "gemini-weekly",
              "name": "Weekly Limit Remaining",
              "window": "weekly",
              "remaining_fraction": 0.97,
              "reset_time": "2027-01-09T00:21:33Z"
            }
          ]
        }
      ]
    }
  }
}
```

Vem numa linha só, com `conversation_id`, `response` (texto) e `usage` (tokens, todos 0) na raiz, que o leitor ignora. Por garantia, o leitor também aceita `{"description", "groups"}` direto na raiz.

## Campos usados

| Campo | Uso |
|---|---|
| `groups[].buckets[].id` | `gemini-5h` → janela "5 h" (`five_hour`); `gemini-weekly` → "Semana" (`seven_day`). Outros ids `gemini-*` com `window` `weekly` ou `5h` caem na mesma regra. `3p-*` é ignorado. |
| `remaining_fraction` | 0 a 1. Usado = 100 × (1 − fração). |
| `reset_time` | ISO 8601. Ano 1970 ou inválido: sem data. |

Nenhum outro campo é lido. A saída não traz e-mail; mesmo assim, nada dela vai para o log.

## Erros

| Saída (stdout ou stderr) | Resultado |
|---|---|
| "sign in" | sem login (`needsAuth`) |
| "rate limit", "429", "RESOURCE_EXHAUSTED" | `backoff` |
| "unexpected argument" | `error` (CLI antigo) |
| JSON sem balde `gemini-*` | `none` |
| outra coisa | `error` |
