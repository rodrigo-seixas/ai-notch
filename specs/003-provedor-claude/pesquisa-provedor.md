# Pesquisa do provedor: Claude (insumo do `/spec-provider`)

**Data**: 2026-12-26. Fontes no fim. Nenhum arquivo real de credencial foi lido: o formato vem do código aberto de ferramentas que leem o mesmo arquivo e da documentação da referência (CodeNotch, só comportamento).

## Fatos (com fonte)

| # | Pergunta | Resposta | Fonte |
|---|---|---|---|
| 1 | Credencial | O Claude Code guarda o login em `%USERPROFILE%\.claude\.credentials.json` (no Windows; no macOS fica no Keychain). Objeto `claudeAiOauth` com `accessToken`, `refreshToken`, `expiresAt` (milissegundos desde 1970), `scopes` e `subscriptionType` (por exemplo, `max`, `pro`). | [ai-usagebar `creds.rs`](https://crates.io/crates/ai-usagebar), [CodeNotch Windows README](https://github.com/vinzdg/codenotch/tree/main/windows) |
| 2 | Quem renova | O próprio Claude Code (CLI) renova quando roda. O Claude Code dentro do app Claude Desktop **não** escreve esse arquivo. Renovar com o `refreshToken` troca o refresh token e derruba o login do CLI, então o AI Notch nunca renova. | CodeNotch Windows README; ai-usagebar (comentário sobre rotação do refresh token) |
| 3 | Emissor | O arquivo só tem tokens da Anthropic. O token de acesso do OAuth do Claude começa com `sk-ant-oat`: serve como verificação de que o token é do emissor certo antes de enviar. | hipótese a confirmar com o formato do token nas fixtures das ferramentas de referência |
| 4 | Endpoint | `GET https://api.anthropic.com/api/oauth/usage`, cabeçalhos `Authorization: Bearer {accessToken}` e `anthropic-beta: oauth-2025-04-20`. **Interno, não documentado**: é o que o `/usage` do Claude Code consulta. | [cship `usage_limits.rs`](https://crates.io/crates/cship), CodeNotch README |
| 5 | Resposta | Objetos opcionais `five_hour`, `seven_day`, `seven_day_opus`, `seven_day_sonnet` (e outros que podem aparecer), cada um com `utilization` (0 a 100) e `resets_at` (ISO 8601 ou `null`); `extra_usage` (créditos extras) opcional. Qualquer janela pode vir `null`. | cship `usage_limits.rs` |
| 6 | Limites de uso | Sem limite publicado. A referência usa no mínimo 5 minutos entre tentativas por conta e respeita o `Retry-After` inteiro (segundos ou data HTTP), guardando o prazo entre reinícios. | CodeNotch README; constituição, princípio III |
| 7 | Termos de uso | Endpoint interno: pode mudar sem aviso. O token é do próprio usuário e vai só para o servidor da Anthropic. Risco aceito: isolar o formato num único módulo (constituição, restrições). | constituição |

## Hipóteses a validar na implementação

- O token começa com `sk-ant-oat` (fato 3). Se não for sempre assim, a verificação do emissor vira "o arquivo é do Claude Code e o endpoint é sempre `api.anthropic.com`".
- A janela de 5 horas é a que o `/usage` do Claude Code mostra primeiro ("sessão atual"), por isso é a do anel.

## Fixtures previstas (`tests/fixtures/claude/`, todas sintéticas)

- `credentials.sample.json` (válido), `credentials-expirado.sample.json`, `credentials-sem-oauth.sample.json`, `credentials-nao-json.sample.txt`, `credentials-emissor-estranho.sample.json`
- `usage-ok.json` (5h e semanal), `usage-com-modelos.json` (com Opus e Sonnet), `usage-sem-nada.json` (todas as janelas `null`), `usage-reset-nulo.json`, `usage-campo-desconhecido.json`, `usage-nao-json.txt`
- Respostas HTTP simuladas no teste: 200, 401, 403, 429 com `Retry-After` em segundos e em data HTTP, 500, tempo esgotado e sem rede.
