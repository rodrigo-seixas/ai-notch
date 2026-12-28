# Pesquisa do provedor Codex (insumo para o `/speckit-specify`)

Preparada em 27/12/2026 com a skill `spec-provider`. Virou a spec 005 (`specs/005-provedor-codex/`) com o ok do Rodrigo em 27/12/2026. A lista completa de fixtures e o Codex falso estão em `specs/005-provedor-codex/tasks.md` (T002 e T003).

## 1. Fatos (com fonte) e hipóteses

| Pergunta | Resposta | Fato ou hipótese | Fonte |
|---|---|---|---|
| Interface oficial para ler o consumo | `codex app-server`, um protocolo JSON-RPC (JSONL por stdio) que a OpenAI documenta "para uma integração profunda dentro do seu próprio produto". O método `account/rateLimits/read` busca os limites do ChatGPT, e a notificação `account/rateLimits/updated` avisa quando mudam. | Fato | [Codex App Server](https://developers.openai.com/codex/app-server), [PR 5302 do Codex](https://github.com/openai/codex/pull/5302) |
| Quem cuida do login | No modo gerenciado pelo ChatGPT, o próprio Codex renova os tokens. `account/read` informa a conta e o plano e pode pedir a renovação. O AI Notch não precisaria ler nem enviar token nenhum. | Fato | Codex App Server |
| Identificação do cliente | O `initialize` leva `clientInfo` (`name`, `title`, `version`), que a OpenAI usa para identificar o cliente nos registros de conformidade. | Fato | Codex App Server |
| Formato da resposta | `rateLimits` com `primary` e `secondary`, cada um com `usedPercent`, `windowDurationMins` e `resetsAt` (segundos Unix). Há também `credits` e `planType`. Janela de 300 min = 5 h; 10.080 min = semana. | Hipótese forte: nomes vistos em projetos abertos que usam o método; o schema exato sai de `codex app-server generate-json-schema` na versão instalada. | [codexusage](https://docs.rs/crate/codexusage/0.4.0/source/src/app/codex_limits.rs), [CodexBar](https://github.com/bcharleson/codexbar/blob/main/docs/codex.md) |
| Janelas por plano | Planos pagos: 5 h e semanal. Plano Free: uma janela mensal (o CodeNotch do Rodrigo mostrou "Limite mensal 51%, renova 5 de jan., Free"). | Fato (README do CodeNotch e print do Rodrigo) | [CodeNotch para Windows](https://github.com/vinzdg/codenotch/blob/main/windows/README.md) |
| Onde fica o login | `%USERPROFILE%\.codex\auth.json` ou o Gerenciador de Credenciais do Windows, conforme `cli_auth_credentials_store`. O CLI e a extensão da IDE compartilham o login. A documentação não diz se o app de desktop do Codex compartilha. | Fato, com lacuna sobre o app de desktop | [Autenticação do Codex](https://learn.chatgpt.com/docs/auth) |
| O login vence se só o app for usado? | Pela documentação, o Codex renova os tokens "durante o uso". Pelo app-server, o próprio `codex` renova ao responder, então o AI Notch não dependeria de você abrir o Codex. | Hipótese a confirmar no Windows | Autenticação do Codex, Codex App Server |
| Caminho alternativo (não recomendado) | `GET https://chatgpt.com/backend-api/wham/usage` com o token do `auth.json`. É um endpoint interno, sem documentação. Teria o mesmo problema de login vencido do Claude. | Fato (endpoint usado por vários projetos) | CodexBar, codexusage |
| Termos | O app-server é oferecido pela OpenAI para integrações, e o `clientInfo` identifica o AI Notch. A documentação manda tratar o `auth.json` como senha. Ler o token direto seria a mesma zona cinzenta do Claude. | Fato | Codex App Server, Autenticação do Codex |
| Custo | Cada leitura abre o `codex` por alguns segundos. O CodeNotch limita a chamada a 20 s, roda o processo escondido e não envia pedido ao modelo. Tempo e memória no Windows ainda não foram medidos. | Hipótese a medir | CodeNotch para Windows |
| Polling | A cada 5 min, com recuo em caso de erro. Não há limite publicado para `account/rateLimits/read`. | Hipótese (mesma regra do Claude) | — |

## 2. Descrição proposta para o `/speckit-specify`

**Problema:** o Rodrigo usa o Codex (plano Free, limite mensal) e só vê quanto gastou abrindo o Codex. Ele quer ver o consumo no notch, ao lado do Claude.

**Histórias:**
1. Ver o consumo do Codex num segundo anel do notch, com o percentual escrito e o reinício no card.
2. Entender quando o dado está velho, quando o login do Codex precisa ser refeito e quando o Codex não está instalado.
3. Ver as duas contas (Claude e Codex) no mesmo card, cada uma com o próprio estado.

**Critérios de aceitação:** os seis estados da constituição (`ok`, `stale`, `needsAuth`, `backoff`, `error`, `none`). `codex` não instalado → `none`. Sem login → `needsAuth`. O processo que não responde em 20 s é encerrado → `error`. Resposta sem janela → `none` (nada medido). Erro de limite → `backoff`. O AI Notch nunca lê `auth.json` nem o Gerenciador de Credenciais. O processo roda escondido e nunca manda pedido ao modelo. A janela mensal do plano Free aparece com o nome "Mês".

**Fora de escopo:** créditos pagos, várias contas do Codex, o endpoint interno `wham/usage` e a leitura de sessões locais.

## 3. Fixtures (sintéticas, em `tests/fixtures/codex/`)

- `app-server-limites-pago.jsonl`: `initialize` e `account/rateLimits/read` com 5 h e semana.
- `app-server-limites-free.jsonl`: só a janela mensal.
- `app-server-sem-janelas.jsonl`: `rateLimits` vazio.
- `app-server-nao-logado.jsonl`: `account/read` sem conta.
- `app-server-erro-limite.jsonl`: erro de limite do servidor.
- `app-server-campo-desconhecido.jsonl`: campos novos, que devem ser ignorados.
- `app-server-saida-invalida.txt`: saída que não é JSON.
- Um `codex` falso para os testes (pacote Rust só de teste) que responde com essas fixtures, demora demais ou sai com erro.

## 4. Testes curtos no Windows do Rodrigo (antes da spec)

1. `Get-Command codex` e `codex --version`: o CLI está instalado? Se não, o app de desktop do Codex traz um `codex.exe` próprio?
2. `Test-Path "$env:USERPROFILE\.codex\auth.json"`: só diz se o arquivo existe, sem abrir.
3. Como você usa o Codex: app de desktop, extensão do VS Code ou terminal?

## 5. Resultado dos testes no Windows (27/12/2026)

- O Rodrigo usa o Codex pelo app de desktop, instalado pela Microsoft Store em dois pacotes: `OpenAI.Codex` (26.1218) e `OpenAI.CodexPrimaryRuntime`.
- O `codex` não existe como comando no terminal. Os atalhos de execução do pacote são só `codex-chrome-native-host.exe` e `codex-core-command-runner.exe`. Não há um `codex.exe` que outro programa possa chamar. O executável do runtime fica em `C:\Program Files\WindowsApps`, uma pasta protegida, e o nome dela muda a cada versão.
- `%USERPROFILE%\.codex\auth.json` existe. O app de desktop guarda o login no mesmo lugar que o CLI. O arquivo não foi aberto.
- **Consequência**: para usar o app-server oficial, o Codex CLI precisa estar instalado (uma vez). Ele usa o mesmo `auth.json` e o mesmo login do app, sem pedir login de novo. A alternativa sem instalar nada é ler o `auth.json` e chamar o endpoint interno `wham/usage`, a mesma zona cinzenta do Claude.
