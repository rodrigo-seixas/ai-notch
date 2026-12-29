# Pesquisa: Consumo do Grok no notch

Base: [docs/pesquisa-provedor-grok.md](../../docs/pesquisa-provedor-grok.md) e a sonda rodada pelo Rodrigo no Windows em 29/12/2026.

## R1. Caminho pelo CLI

- **Decisão (proposta do Claude, a confirmar pelo Rodrigo na validação)**: ler a cota pelo `grok agent stdio`, o modo do Grok Build que conversa por JSON-RPC 2.0 na entrada e na saída padrão.
- **Por quê**: é o mesmo modelo do Codex. O AI Notch não lê nem envia o token; o CLI oficial cuida do login e da renovação.
- **Alternativas**: `grok usage --json` não funciona no Windows ("can't show your plan's usage here yet"). Ler o token do login e chamar o endereço interno da xAI fica fora de escopo (mesma zona cinzenta do Claude).

## R2. Pedidos e formato

- **Decisão**: dois pedidos, `initialize` com `protocolVersion: 1` e `clientCapabilities` sem arquivos nem terminal, e `_x.ai/billing` com `params: {}`. Exatamente o que a sonda mandou.
- **Formato visto no Windows (Grok Build 1.0.122)**: `result.config.creditUsagePercent` (28.0), `result.config.currentPeriod` com `type: USAGE_PERIOD_TYPE_WEEKLY`, `start` e `end` (RFC 3339), `billingPeriodStart` e `billingPeriodEnd`, `prepaidBalance.val`, `isUnifiedBillingUser`, e `result.subscription_tier` ("SuperGrok"). O 28% e o reinício em 01/01 às 17:42 (horário de Brasília) bateram com o `/usage` do CLI.
- **Interpretação**: percentual = `creditUsagePercent`, limitado a 100; reinício = `currentPeriod.end` (ou `billingPeriodEnd`); nome da janela pelo tipo ("Semana") ou pela duração; plano "Plano SuperGrok" ou "Plano SuperGrok Heavy". O formato antigo (`monthlyLimit.val` e `usage.totalUsed.val`, em centavos) vira `usado / limite`; limite zero é "sem medição".
- **Ignorado**: saldo pré-pago, `isUnifiedBillingUser` e qualquer campo de conta.

## R3. Onde está o CLI

- **Decisão**: `grok.exe`, depois `grok.cmd`, nas pastas do PATH do usuário, relido do registro a cada tentativa (mesma função do Codex). Não instalado é `none` com motivo `notInstalled`, e o Grok não aparece no notch.

## R4. Do resultado ao estado

| Resposta | Estado |
|---|---|
| Cota com percentual | `ok` (depois `stale` se envelhecer) |
| Sem percentual (Heavy) ou limite zero | `none`, sem medição |
| Erro com código -32000 ou mensagem de login | `needsAuth` (ou "!" que some, se nunca leu) |
| Erro com 429 ou "rate limit" | `backoff` (sem `Retry-After`: padrão de 15 min, como o Codex) |
| Método inexistente (-32601), outro erro, formato mudado | `error`, motivo `rpc` ou `formato` no log |
| Processo não abre, sai, fica mudo 20 s ou escreve lixo | `error`, motivo `abrir`, `saiu`, `tempo` ou `ilegivel` |

- **Hipótese**: as respostas de erro (sem login, login vencido, limite) ainda não foram vistas de verdade. As fixtures seguem o protocolo (código -32000 para autenticação). Se o formato real for outro, o pior caso é `error` em vez de `needsAuth`, nunca um número errado.

## R5. Processo compartilhado

- **Decisão**: o código de abrir o processo escondido, o Job Object, o tempo limite e a leitura de linhas saiu de `codex/rpc.rs` para `cli_rpc.rs`, sem mudar o comportamento. Os testes do Codex continuam passando.
