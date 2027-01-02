# Pesquisa dos provedores Gemini e Muse

_01/01/2027. Pedido do Rodrigo: Gemini e Muse na próxima versão (depois da 0.17.0). "Muse" é o Muse Code, da Meta (confirmado pelo Rodrigo)._

## Decidido

- O Gemini entra na 0.18.0 pelo Antigravity CLI (decisão do Rodrigo, 01/01/2027).
- O Muse fica de fora por enquanto (decisão do Rodrigo, 02/01/2027): o plano gratuito da Meta vale só para o app Muse (chat, com limite semanal), que não tem leitura oficial; o Muse Code da conta dele responde `no_allowance`. Volta quando houver um plano do Muse Code para validar.
- O caminho é o mesmo do Codex, do Grok e do Copilot: perguntar ao CLI instalado, sem ler o login dele.

## Gemini

- Desde 18/06/2026, quem usa conta pessoal do Google (grátis ou Google One) passa do **Gemini CLI** para o **Antigravity CLI** (`agy`). O Gemini CLI segue para contas de empresa (Code Assist e Workspace) e chave de API. Fonte: [Gemini CLI, cotas e preços](https://geminicli.com/docs/resources/quota-and-pricing/).
- **Antigravity CLI:** instala com `winget install Google.AntigravityCLI` ou `irm https://antigravity.google/install.ps1 | iex` ([guia do Flutter](https://docs.flutter.dev/ai/antigravity-cli.md)); o `agy.exe` do pacote vem de `storage.googleapis.com/antigravity-public/antigravity-cli/`. Tem um comando oficial, só de leitura, `agy usage --json` (desde a 1.5.22). Devolve grupos `gemini-*` e `3p-*` (modelos de terceiros), cada um com janela de 5 horas e semanal, com percentual e reinício. Janela não usada vem com reinício em `1970-01-01`. Sem login: "Please sign in to view account usage". Fontes: [planos e cotas do Antigravity](https://antigravity.google/docs/cli/credits/), [PR do t3code que lê o `agy usage`](https://github.com/pingdotgg/t3code/pull/47750).
  - Planos: Free e Google AI Plus têm limite semanal; Pro e Ultra, janela de 5 horas mais limite semanal. Encaixa nos dois anéis (sessão e semana), como o Claude.
- **Gemini CLI:** só mostra a cota na tela interativa (`/stats model`); não há comando de leitura. Limite diário de pedidos (1.000 a 2.000 conforme o plano). Proposta: fica fora até alguém pedir.

### Instalação no Windows do Rodrigo (01/01/2027)

- `winget install Google.AntigravityCLI` instalou a 1.6.7 e criou o atalho `agy` (o winget põe os atalhos em `%LOCALAPPDATA%\Microsoft\WinGet\Links`). O app precisa procurar o `agy.exe` ali também, além do PATH e de `%LOCALAPPDATA%\agy\bin`.

## Muse Code (Meta)

- CLI `muse`, binário nativo, com instalador para Windows (`irm https://dev.meta.ai/install.ps1 | iex`).
- Comando `muse usage` mostra a janela atual, o uso da semana, os reinícios e o plano, sem rodar o modelo; aceita `--json`. Fonte secundária: [Muse Code, instalação e uso](https://aq.dev/agents/muse-code/). A página oficial de assinaturas não abriu daqui; a sonda confirma.
- Login em `~/.config/muse` (`auth.json`). O app **não** lê esse arquivo (mesma regra dos outros provedores); a pasta entra na lista de nomes proibidos da spec.

### Resultado no Windows do Rodrigo (01/01/2027)

- Muse Code 1.5.5 instalado pelo instalador oficial em `%LOCALAPPDATA%\Programs\muse\muse.cmd`.
- `muse usage --json`, sem plano: `{"schemaVersion":1,"allowance":null,"reason":"no_allowance","hint":null}`. A conta sem assinatura não tem cota: um pedido ao modelo volta com erro 402 de cobrança.
- O `muse` se recusa a abrir numa pasta que contém a pasta temporária do Windows (a pasta do usuário ou `C:\`): "runtime host failed to start: TMPDIR ... inside the configured workspace". O `muse usage` rodou numa subpasta de Documentos. O app precisa rodar o comando numa pasta neutra (por exemplo, a pasta de dados do AI Notch).
- Ainda não há amostra de `allowance` preenchido.

## Sonda

`scripts/gemini-muse-usage-probe.ps1` procura `agy`, `gemini` e `muse` no PATH, mostra a versão e roda `agy usage --json` e `muse usage --json`, com 30 s de limite. E-mail e campos de conta viram `<omitido>`. O resultado vira fixture sintética em `tests/fixtures/<provedor>/`.

## Perguntas em aberto

1. Qual plano do Google e da Meta o Rodrigo tem, e quais CLIs estão instalados no Windows dele.
2. Formato exato do JSON dos dois comandos (a sonda responde).
3. Se o Gemini CLI de empresa entra (proposta: não, por ora).
