# Contrato: cota do Copilot pelo Copilot CLI

Confirmado com o GitHub Copilot CLI 1.0.98 (Linux, sem login, e Windows do Rodrigo, plano Free, 01/01/2027).

## Processo

`copilot --headless --no-auto-update --stdio`, escondido. No Windows, resolver `copilot.exe` ou `copilot.cmd` (nunca `copilot.ps1`).

## Transporte

JSON-RPC 2.0 com cabeçalho `Content-Length: N\r\n\r\n` seguido de N bytes de JSON (igual ao LSP). Diferente do Codex e do Grok, que usam uma linha por mensagem.

## Chamadas

1. `{"jsonrpc":"2.0","id":1,"method":"ping","params":{}}` → `result.protocolVersion` (3 no 1.0.98). Opcional.
2. `{"jsonrpc":"2.0","id":2,"method":"account.getQuota","params":{}}`.

## Resposta com cota (valores sintéticos)

```json
{"jsonrpc":"2.0","id":2,"result":{"quotaSnapshots":{
  "chat":{"isUnlimitedEntitlement":false,"entitlementRequests":200,"usedRequests":60,
          "remainingPercentage":70,"resetDate":"2027-02-01T00:00:00.000Z","hasQuota":true},
  "completions":{"isUnlimitedEntitlement":false,"entitlementRequests":2000,"usedRequests":200,
          "remainingPercentage":90,"resetDate":"2027-02-01T00:00:00.000Z","hasQuota":true},
  "premium_interactions":{"isUnlimitedEntitlement":false,"entitlementRequests":0,"usedRequests":0,
          "remainingPercentage":0,"resetDate":"2027-02-01T00:00:00.000Z","hasQuota":false}}}}
```

Outros campos vistos: `usageAllowedWithExhaustedQuota`, `overage`, `overageAllowedWithExhaustedQuota`, `tokenBasedBilling`. O app ignora.

- Percentual usado = `100 - remainingPercentage`, limitado a 0..100.
- Só conta uma cota com `hasQuota: true` e `isUnlimitedEntitlement: false`.
- `resetDate` no passado ou até 1 minuto depois da leitura: reinício desconhecido (o Free devolve a hora da consulta).

## Erros

- Sem login: `{"error":{"code":-32603,"message":"Request account.getQuota failed with message: Not authenticated. Please authenticate first."}}` → sem login (o "!" que some).
- `-32601`: CLI antigo → `error`.
- Mensagem com "rate limit" ou "429" → `backoff`.
