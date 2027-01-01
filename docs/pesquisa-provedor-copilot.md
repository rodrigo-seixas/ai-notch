# Pesquisa do provedor Copilot (insumo para o `/speckit-specify`)

Preparada em 01/01/2027 com a skill `spec-provider`, a pedido do Rodrigo ("Pode fazer o copilot agora sim"). Nada aqui é spec ainda: é o levantamento para ele confirmar o caminho.

## 1. Fatos (com fonte) e hipóteses

| Pergunta | Resposta | Fato ou hipótese | Fonte |
|---|---|---|---|
| Como o Copilot cobra hoje | Desde 01/06/2026, por **AI Credits** (1 crédito = US$ 0,01), no lugar das premium requests. Pro: 1.500 créditos/mês; Pro+: 7.000; Max: 20.000. Free e Student têm cota sem número publicado. Planos anuais antigos seguem com premium requests até vencer. | Fato | [Cobrança por uso para indivíduos](https://docs.github.com/en/copilot/concepts/billing/usage-based-billing-for-individuals), [Blog do GitHub](https://blog.github.com/news-insights/company-news/github-copilot-is-moving-to-usage-based-billing/) |
| Janela | **Uma só, mensal.** Reinicia às 00:00 UTC do dia 1 de cada mês, fixo, sem seguir a data da cobrança. Sobra não acumula. Não há janela de sessão nem semanal publicada. | Fato | Cobrança por uso para indivíduos |
| Caminho pelo CLI (recomendado) | O Copilot CLI (`copilot`) roda como servidor com `copilot --headless --no-auto-update --stdio` (os mesmos argumentos do SDK oficial em Node; testado com o CLI 1.0.98: `ping` responde com `protocolVersion: 3` e, sem login, `account.getQuota` devolve o erro -32603 "Not authenticated"), JSON-RPC 2.0 com cabeçalho `Content-Length` (igual ao LSP). O método `account.getQuota` devolve `quotaSnapshots` (`premium_interactions`, `chat`, `completions`), cada um com `entitlementRequests` (`-1` = ilimitado), `usedRequests`, `remainingPercentage` e `resetDate` (ISO 8601). É o mesmo modelo do Codex e do Grok: quem tem o login e fala com o GitHub é o CLI; o AI Notch não lê token. | Fato para o método e os campos (documentação do SDK oficial); hipótese para o nome da chave com AI Credits e para o comportamento no Windows | [SDK: uso e cobrança](https://docs.github.com/en/copilot/how-tos/copilot-sdk/features/usage-and-billing), [SDK em Rust](https://docs.rs/crate/github-copilot-sdk/1.0.3/source/README.md) |
| Caminho pela API oficial (alternativa) | `GET /users/{usuario}/settings/billing/ai_credit/usage` com token fino de permissão "Plan" (leitura). Devolve os itens de uso do mês (`grossQuantity`, `discountQuantity`...), **sem o total incluído**: o percentual teria de ser calculado com o tamanho do plano digitado pelo usuário. Exige que o usuário crie um token e cole no app (ficaria no Gerenciador de Credenciais do Windows). Não cobre licença paga por empresa. | Fato | [REST: uso de cobrança](https://docs.github.com/ja/rest/billing/usage) |
| Caminho interno (não recomendado) | `GET https://api.github.com/copilot_internal/user` com o token OAuth do Copilot do VS Code, fingindo ser o editor (`Editor-Version: vscode/...`). Interno, sem documentação, e exige ler o login de outra ferramenta. | Fato (usado pelo CodexBar) | [CodexBar: Copilot](https://www.mintlify.com/steipete/codexbar/providers/copilot) |
| Onde fica o login | Com o caminho pelo CLI, não importa: o CLI guarda e renova o próprio login (`copilot` → `/login`). O AI Notch não lê esse arquivo. | Fato | SDK em Rust |
| Polling | Não há limite publicado para `account.getQuota`. Proposta: a regra dos outros provedores, a cada 5 min com recuo em erro. | Hipótese | — |
| Termos | O SDK é oficial do GitHub e o `account.getQuota` é parte dele. Risco baixo. O caminho interno seria zona cinzenta. | Fato | SDK: uso e cobrança |

## 2. Descrição proposta para o `/speckit-specify`

**Problema:** quem usa o Copilot só vê quanto dos créditos do mês já gastou abrindo o github.com ou o ícone do Copilot no editor.

**Histórias:**
1. Ver o consumo do mês do Copilot num anel do notch, com o ícone oficial, o percentual e o reinício (dia 1) no card.
2. Entender quando o dado está velho, quando é preciso entrar de novo (`copilot` → `/login`) e quando o Copilot CLI não está instalado.
3. Ver o Copilot na seção Provedores, com o estado, e poder ligá-lo e ordená-lo no notch (spec 016).

**Critérios de aceitação:**
- Os seis estados da constituição: `ok`, `stale`, `needsAuth`, `backoff`, `error` e `none`.
- `copilot` não instalado: `none` (não aparece no notch).
- Sem login: "!" que some depois do tempo do tema (spec 011). Login vencido: `needsAuth`.
- Processo sem resposta em 20 s: encerrado, `error`.
- `entitlementRequests = -1` (ilimitado) ou sem `remainingPercentage`: `none`, nada medido, nunca 0%.
- Erro de limite: `backoff`.
- O AI Notch nunca lê o login do Copilot nem do `gh`, e o processo roda escondido, sem pedido ao modelo.

**Fora de escopo:** licença paga por empresa (orçamento do administrador), gasto extra em US$, detalhe por modelo, a API de cobrança com token colado e o endpoint interno.

## 3. Fixtures (sintéticas, em `tests/fixtures/copilot/`)

- `quota-ok.jsonl`: resposta de `account.getQuota` com percentual e `resetDate`.
- `quota-ilimitado.jsonl`: `entitlementRequests = -1`.
- `quota-sem-snapshot.jsonl`: `quotaSnapshots` vazio.
- `nao-logado.jsonl`: erro de autenticação.
- `metodo-inexistente.jsonl`: erro `-32601` (CLI antigo).
- `erro-limite.jsonl`: erro de limite.
- `saida-invalida.txt`: cabeçalho `Content-Length` quebrado.

## 4. O que falta confirmar no Windows (com o Rodrigo)

- Qual plano do Copilot ele tem (Free, Pro, Pro+, Max ou pela empresa) e se é mensal ou anual (o anual ainda conta premium requests).
- Se tem o Copilot CLI instalado e logado (`copilot --version`).
- Rodar a sonda `scripts/copilot-quota-probe.ps1`, que pergunta a cota pelo mesmo caminho que o app vai usar, e mandar a saída (dados de conta omitidos). Ela confirma a chave que o CLI usa para os AI Credits.
