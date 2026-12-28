# Pesquisa técnica: Consumo do Codex no notch

Os fatos do provedor estão em [`docs/pesquisa-provedor-codex.md`](../../docs/pesquisa-provedor-codex.md). Aqui ficam as decisões de implementação. O esquema do protocolo foi conferido em 27/12/2026 com o Codex CLI 0.180.0 (`codex app-server generate-json-schema`), num ambiente isolado e sem login.

## R1. Fonte oficial e sem credencial

- **Decisão**: usar só o `codex app-server` do Codex CLI instalado. O AI Notch não abre nada em `%USERPROFILE%\.codex` nem no Gerenciador de Credenciais.
- **Por quê**: é a interface que a OpenAI documenta para integrar o Codex a outros produtos, e o próprio Codex renova o login (modo gerenciado). Resolve o problema de login vencido da spec 003 e mantém o app fora da zona cinzenta dos termos.
- **Alternativas rejeitadas**: ler `auth.json` e chamar `chatgpt.com/backend-api/wham/usage` (endereço interno, login que vence); usar o `codex.exe` de dentro do app da Microsoft Store (pasta protegida, nome muda a cada versão).

## R2. Achar o Codex CLI

- **Decisão**: procurar no `PATH` do usuário, nesta ordem: `codex.exe`; depois `codex.cmd` (instalação pelo npm), seguindo dele até o executável nativo do pacote (`node_modules/@openai/codex/.../codex.exe`). Sem executável nativo, rodar o `codex.cmd` pelo `cmd.exe /d /c`. Nada encontrado → `none` com motivo `notInstalled`. A busca é refeita a cada tentativa, então instalar o CLI com o app aberto funciona na próxima leitura.
- **A confirmar no Windows (T001)**: o caminho do executável nativo na instalação do npm e se o `codex.cmd` funciona sem janela.

## R3. Conversa com o app-server

- **Transporte**: JSONL pela entrada e saída padrão (padrão do `codex app-server`).
- **Sequência**: `initialize` com `clientInfo { name: "ai_notch", title: "AI Notch", version }` → notificação `initialized` → `account/rateLimits/read` com `{ "excludeResetCreditDetails": true }` (dispensa a consulta de créditos, que está fora de escopo). Se a leitura voltar com erro, uma segunda pergunta, `account/read` com `{}` (sem pedir renovação), diz se há login.
- **Mensagens sem `id`** (notificações, como `remoteControl/status/changed`) são ignoradas. As respostas são casadas pelo `id`.
- **Fim**: depois da resposta, o app fecha a entrada padrão e espera o processo sair; se não sair em 2 s, encerra.
- **Medido aqui (sem login)**: resposta de `initialize` em 0,07 s; `account/rateLimits/read` volta com erro `-32600` "codex account authentication required to read rate limits"; `account/read` volta com `account: null` e `requiresOpenaiAuth: true`.

## R4. Do resultado ao estado

| O que o Codex respondeu | `Outcome` | Estado |
|---|---|---|
| `rateLimits` com pelo menos uma janela | `Read` | `ok` |
| `rateLimits` sem `primary` nem `secondary` | `NothingMeasured` | `none` |
| erro na leitura e `account/read` com `account: null` | `AuthFailed` | `needsAuth` |
| erro com "429", "rate limit" ou "too many requests" na mensagem | `RateLimited(None)` | `backoff` (15 min) |
| outro erro, saída ilegível, processo que sai antes, 20 s sem resposta | `Failed` | `error` ou `stale` |
| Codex CLI não encontrado | `NotInstalled` (novo) | `none` (`notInstalled`) |

`rateLimitReachedType` (o usuário estourou a cota) não é erro de leitura: a janela vem com 100%, e o anel mostra isso.

O reconhecimento de "429" pela mensagem é uma hipótese: o protocolo não tem código próprio para isso. Fica isolado em `codex/response.rs`, com teste, e é revisto se aparecer no log real.

## R5. Janelas e nomes

- `primary` e `secondary` são as janelas. `windowDurationMins` dá o nome: 300 → "Sessão atual (5 h)"; 10.080 → "Semana"; de 40.000 a 46.000 (cerca de um mês) → "Mês"; outro valor → "Janela de N h" ou "Janela de N dias"; nulo → "Limite".
- `usedPercent` é inteiro; `resetsAt` vem em segundos e vira ms; nulo = "reinício não informado".
- O anel usa `primary`; sem ela, `secondary`.
- `planType` vira "Plano Free", "Plano Plus", "Plano Pro" e assim por diante; `unknown` ou ausente, sem plano.
- `rateLimitsByLimitId`, `credits`, `individualLimit`, `rateLimitResetCredits`, `rateLimitUpsell`, `accountId` e `spendControlReached` são ignorados (fora de escopo; `accountId` nunca é guardado).

## R6. Memória e tempo do Codex aberto

- **Medido aqui (Linux, sem login)**: o processo nativo do Codex ocupa cerca de 89 MB enquanto está aberto e responde em menos de 0,1 s.
- **Decisão**: a meta de 50 MB vale para o AI Notch. O Codex aberto é medido à parte e informado no PR com o pico somado (AI Notch + Codex), como sugerido em 27/12. Como ele fica aberto menos de 2 s a cada 5 min, não muda a memória do AI Notch parado.
- **A medir no Windows (quickstart, Cenário E)**: pico somado e tempo da leitura com login.

## R7. Processo escondido e seguro

- Aberto com `CREATE_NO_WINDOW`, sem herdar console, com `kill_on_drop` e com a saída de erro descartada (pode ter dados da conta). Argumentos fixos: só `app-server`. Ambiente herdado do usuário, para respeitar `CODEX_HOME`.
- Linha da saída padrão com mais de 1 MB é tratada como ilegível. Nenhuma linha vai para o log.
- O tipo que lê `account/read` só tem `account` (presente ou nulo) e `requiresOpenaiAuth`; e-mail, `userId` e `workspaceRouting` não são lidos.

## R8. Dois provedores no notch e no card

- **Notch**: um anel por provedor que tenha leitura (Claude, depois Codex). O símbolo do provedor fica no centro do anel, desenhado com a cor do texto do tema: um balão de conversa para o Claude e chaves `{ }` para o Codex. São símbolos genéricos, sem logotipo. Provedor em `none` ou `error` não ocupa espaço.
- **Card**: uma seção por provedor, com título ("Claude", "Codex"), janelas e rodapé próprio. A medição de altura e o crescimento da janela continuam como na spec 003 (R11).
- **Configurações**: uma linha por provedor.

## R9. Laço comum

- `providers.rs` roda um provedor de cada vez, a cada 30 s confere quem está na hora (regra de 5 min por provedor) e emite `provider://changed` com o retrato de quem mudou. Nunca há duas leituras do Codex ao mesmo tempo, porque o laço é sequencial.
- O Claude não muda de comportamento: os testes da spec 003 continuam valendo.
