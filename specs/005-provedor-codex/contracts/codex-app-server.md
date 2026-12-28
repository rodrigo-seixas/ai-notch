# Contrato: o que o AI Notch envia e lê do Codex

Conferido com o esquema gerado pelo Codex CLI 0.180.0. Exemplos sintéticos.

## Envio (uma linha JSON por mensagem)

```json
{"id":1,"method":"initialize","params":{"clientInfo":{"name":"ai_notch","title":"AI Notch","version":"<versão do app>"}}}
{"method":"initialized"}
{"id":2,"method":"account/rateLimits/read","params":{"excludeResetCreditDetails":true}}
```

Só quando a resposta 2 for erro:

```json
{"id":3,"method":"account/read","params":{}}
```

Nenhum outro método é enviado (FR-004).

## Leitura

Resposta de `account/rateLimits/read` (campos lidos; o resto é ignorado):

```json
{"id":2,"result":{"rateLimits":{
  "primary":{"usedPercent":51,"windowDurationMins":43200,"resetsAt":1767571200},
  "secondary":null,
  "planType":"free"}}}
```

Erro (sem login, medido):

```json
{"id":2,"error":{"code":-32600,"message":"codex account authentication required to read rate limits"}}
```

Resposta de `account/read` (só `account` presente ou nulo é lido):

```json
{"id":3,"result":{"account":null,"requiresOpenaiAuth":true}}
```

Só conta como resposta a mensagem com `id`, sem `method` e com `result` ou `error`. Notificações, pedidos do servidor e linhas que não são JSON são ignorados (research.md R3).
