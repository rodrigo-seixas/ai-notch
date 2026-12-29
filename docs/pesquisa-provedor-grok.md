# Pesquisa do provedor Grok (insumo para o `/speckit-specify`)

Preparada em 29/12/2026 com a skill `spec-provider`, a pedido do Rodrigo ("implementar o próximo provedor como sendo o Grok"). Virou o rascunho da spec 012 (`specs/012-provedor-grok/`), com o caminho pelo CLI como proposta para o Rodrigo confirmar.

## 1. Fatos (com fonte) e hipóteses

| Pergunta | Resposta | Fato ou hipótese | Fonte |
|---|---|---|---|
| Qual Grok | O Grok Build, CLI oficial e de código aberto da xAI (`grok`). O consumo do CLI sai da mesma cota da assinatura SuperGrok. | Fato | [grok-build no GitHub](https://github.com/xai-org/grok-build), [Limites do Grok](https://christopheralarcon.com/blog/grok-usage-limits-explained) |
| Janelas | Uma cota **semanal** por conta, compartilhada entre chat, imagem, voz, Build e API. A data do reinício é própria de cada conta. Não há janela de 5 h documentada. | Fato (a janela curta é relato de usuários, sem documentação) | Limites do Grok |
| Onde fica o login | `~/.grok/auth.json`, que pode ser trocado por `GROK_HOME`. No Windows, o mais provável é `%USERPROFILE%\.grok\auth.json`. | Fato para o caminho; hipótese para o Windows | [Autenticação do Grok Build](https://raw.githubusercontent.com/xai-org/grok-build/master/crates/codegen/xai-grok-pager/docs/user-guide/02-authentication.md), [CodexBar: Grok](https://raw.githubusercontent.com/steipete/CodexBar/main/docs/grok.md) |
| Quem renova o login | O próprio CLI renova o token em segundo plano. Quando não consegue, ele pede `grok login`. O token dura cerca de 6 h. | Fato | Autenticação do Grok Build, [PR 114949 do Hermes](https://github.com/NousResearch/hermes-agent/pull/114949) |
| Caminho pelo CLI (recomendado) | `grok agent stdio` fala JSON-RPC 2.0 por stdin/stdout. Depois do `initialize` (`protocolVersion: "1"`), o método `_x.ai/billing` devolve a cota. Há também o comando `grok usage --json`, com `status`, `usedPercent` e `period: "weekly"`. O AI Notch não leria nem enviaria token: é o mesmo modelo do Codex (spec 005). | Hipótese forte: o método e os campos vêm de projetos abertos, não da documentação da xAI | CodexBar: Grok |
| Caminho direto (não recomendado) | `GET https://cli-chat-proxy.grok.com/v1/billing?format=credits` com `Authorization: Bearer <token do auth.json>` e `x-xai-token-auth: xai-grok-cli`. É interno e sem documentação. A API pública (`api.x.ai`) não tem endpoint de cota. | Fato (usado por vários projetos) | CodexBar: Grok, PR 114949 do Hermes |
| Formato da resposta | `config.creditUsagePercent` (percentual usado), `config.currentPeriod.start` e `.end` (o reinício é o `end`), `subscriptionTier` (SuperGrok ou SuperGrok Heavy). Versões antigas mandavam `monthlyLimit.val` e `usage.totalUsed.val` em centavos. | Hipótese forte (nomes vistos no CodexBar) | CodexBar: Grok |
| Casos estranhos | Heavy sem percentual quer dizer consumo desconhecido, não 0%. Contas de equipe não têm cota própria. Um `monthlyLimit` 0 já foi lido como "esgotado" sem estar. | Fato (relatos em projetos abertos) | CodexBar: Grok, [CLIProxyAPIHome #126](https://github.com/router-for-me/CLIProxyAPIHome/issues/126) |
| Polling | Não há limite publicado. Proposta: a regra dos outros provedores, a cada 5 min com recuo em erro. | Hipótese | — |
| Termos | O CLI é da xAI e é ele que fala com o servidor. Ler o token direto seria a mesma zona cinzenta do Claude. | Fato | — |

## 2. Descrição proposta para o `/speckit-specify`

**Problema:** quem usa o Grok (SuperGrok) só vê quanto da cota semanal já gastou abrindo o grok.com ou o CLI.

**Histórias:**
1. Ver o consumo semanal do Grok num anel do notch, com o ícone oficial, o percentual e o reinício no card.
2. Entender quando o dado está velho, quando é preciso entrar de novo (`grok login`) e quando o Grok não está instalado.
3. Ver o Grok na seção Provedores, com o estado.

**Critérios de aceitação:**
- Os seis estados da constituição: `ok`, `stale`, `needsAuth`, `backoff`, `error` e `none`.
- `grok` não instalado: `none` (não aparece no notch).
- Sem login: "!" que some depois do tempo do tema (spec 011).
- Login vencido: `needsAuth`.
- Processo sem resposta em 20 s: encerrado, `error`.
- Resposta sem percentual (Heavy, equipe): `none`, nada medido, nunca 0%.
- Erro de limite: `backoff`.
- O AI Notch nunca lê `auth.json`, e o processo roda escondido, sem pedido ao modelo.

**Fora de escopo:** créditos pré-pagos, cupons de reinício, a API paga (`api.x.ai`), contas de equipe e o endpoint interno direto.

## 3. Fixtures (sintéticas, em `tests/fixtures/grok/`)

- `acp-billing-ok.jsonl`: `initialize` e `_x.ai/billing` com percentual e período semanal.
- `acp-billing-formato-antigo.jsonl`: `monthlyLimit` e `totalUsed` em centavos.
- `acp-billing-sem-percentual.jsonl`: Heavy sem percentual.
- `acp-nao-logado.jsonl`: erro de autenticação.
- `acp-metodo-inexistente.jsonl`: erro `-32601` (CLI antigo).
- `acp-erro-limite.jsonl`: erro de limite.
- `usage-json-ok.sample.json`: saída de `grok usage --json`, para o caminho alternativo.

## 4. O que falta confirmar no Windows (com o Rodrigo)

- O Rodrigo tem SuperGrok e o `grok` instalado? Sem isso, não há como validar.
- O `grok` instalado aceita `_x.ai/billing`? Se não aceitar, o caminho alternativo é `grok usage --json`.
- Tempo e memória de cada leitura.
