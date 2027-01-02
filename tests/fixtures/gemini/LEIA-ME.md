# Fixtures do Gemini (spec 019)

Respostas sintéticas do `agy usage --json` (Antigravity CLI). O formato veio da sonda no Windows do Rodrigo (Antigravity CLI 1.6.7, plano Free, 02/01/2027); os números e as datas são inventados. Nenhuma tem dado real de conta.

- `usage-free.json`: Free, só a semana (como a sonda).
- `usage-pro.json`: hipótese de plano pago, 5 horas e semana, com baldes de terceiros (ignorados).
- `usage-raiz.json`: grupos direto na raiz, sem o embrulho `command`.
- `usage-nao-usado.json`: reinício em 1970 (balde não usado).
- `usage-so-terceiros.json`: nenhum balde do Gemini.
- `usage-fracao-invalida.json` e `usage-formato-estranho.json`: formato que mudou.
- `usage-conta-sentinela.json`: campos de conta com valores sentinela, para o teste de vazamento.
- `erro-login-vencido.txt`: hipótese de login vencido (401), com e-mail sentinela.
- `erro-*.txt` e `saida-invalida.txt`: o que o CLI escreve na saída de erro ou fora do formato.
