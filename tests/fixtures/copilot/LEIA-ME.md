# Fixtures do Copilot (spec 018)

Respostas sintéticas do `copilot --headless --no-auto-update --stdio` ao pedido `account.getQuota`, uma mensagem JSON por linha. O Copilot falso dos testes (`copilot::rpc::tests`) põe o cabeçalho `Content-Length` em cada uma. O formato segue a sonda do Rodrigo no Windows (Copilot CLI 1.0.98, plano Free, 01/01/2027), com números inventados e sem nenhum dado de conta.

- `quota-free.jsonl`: chat 30%, sugestões 10%, sem créditos premium; reinício igual à hora da consulta (não informado).
- `quota-premium.jsonl`: créditos premium 42,5% com reinício em 01/02; chat e sugestões ilimitados; um campo novo ignorado.
- `quota-ilimitado.jsonl`, `quota-sem-snapshot.jsonl`: sem medição.
- `quota-formato-estranho.jsonl`: percentual em texto (formato que mudou).
- `nao-logado.jsonl`: o erro real do CLI sem login.
- `erro-limite.jsonl`, `metodo-inexistente.jsonl`, `erro-generico.jsonl`: erros (hipótese de formato, fora o código -32601 do JSON-RPC).
- `notificacoes.jsonl`: notificação, pedido do servidor e resposta de outro id antes da cota.
- `saida-invalida.txt`: cabeçalho sem tamanho válido, enviado como está.
- `conta-sentinela.jsonl`, `login-vencido.jsonl`: dados de conta inventados (`SINTETICO`, `pessoa@example.invalid`) que o teste de vazamento procura no estado, no log e no retrato.
