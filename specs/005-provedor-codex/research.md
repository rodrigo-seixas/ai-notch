# Pesquisa técnica: Consumo do Codex no notch

Os fatos do provedor estão em [`docs/pesquisa-provedor-codex.md`](../../docs/pesquisa-provedor-codex.md). Aqui ficam as decisões de implementação. O esquema do protocolo foi conferido em 27/12/2026 com o Codex CLI 0.180.0 (`codex app-server generate-json-schema`), num ambiente isolado e sem login.

## R1. Fonte oficial e sem credencial

- **Decisão**: usar só o `codex app-server` do Codex CLI instalado. O AI Notch não abre nada em `%USERPROFILE%\.codex` nem no Gerenciador de Credenciais.
- **Por quê**: é a interface que a OpenAI documenta para integrar o Codex a outros produtos, e o próprio Codex renova o login (modo gerenciado). Resolve o problema de login vencido da spec 003 e mantém o app fora da zona cinzenta dos termos.
- **Alternativas rejeitadas**: ler `auth.json` e chamar `chatgpt.com/backend-api/wham/usage` (endereço interno, login que vence); usar o `codex.exe` de dentro do app da Microsoft Store (pasta protegida, nome muda a cada versão).

## R2. Achar o Codex CLI

- **Decisão**: procurar no `PATH` do usuário, nesta ordem: `codex.exe`; depois `codex.cmd` (instalação pelo npm), seguindo dele até o executável nativo do pacote (`node_modules/@openai/codex/.../codex.exe`). Sem executável nativo, abrir o próprio `codex.cmd` com o argumento `app-server`: o Windows o roda pelo `cmd.exe`, e o Rust escapa o argumento (caminhos com espaço, como `C:\Users\WINDOWS 11`, funcionam). Nada encontrado → `none` com motivo `notInstalled`.
- **PATH atualizado**: o processo do app guarda o PATH de quando abriu. A cada tentativa, o PATH é relido do registro (`HKCU\Environment` e `HKLM\...\Session Manager\Environment`), para que instalar o CLI com o app aberto funcione na próxima leitura.
- **Testes**: o caminho do Codex e o `CODEX_HOME` são injetados; nenhum teste usa o PATH de quem roda os testes, para nunca abrir o Codex real.
- **A confirmar no Windows (T001)**: o caminho do executável nativo na instalação do npm e se o `codex.cmd` funciona sem janela.

## R3. Conversa com o app-server

- **Transporte**: JSONL pela entrada e saída padrão (padrão do `codex app-server`).
- **Sequência**: `initialize` com `clientInfo { name: "ai_notch", title: "AI Notch", version }` → notificação `initialized` → `account/rateLimits/read` com `{ "excludeResetCreditDetails": true }` (dispensa a consulta de créditos, que está fora de escopo). Se a leitura voltar com erro, uma segunda pergunta, `account/read` com `{}` (sem pedir renovação), diz se há login.
- **Respostas**: só conta como resposta a mensagem com `id`, sem `method` e com `result` ou `error`. Notificações (sem `id`, como `remoteControl/status/changed`) e pedidos do servidor (com `id` e `method`) são ignorados. Linhas que não são JSON (aviso, banner) também são ignoradas; a leitura só falha por tempo limite, por saída fechada ou por linha acima de 1 MB.
- **Fim**: depois da resposta, o app fecha a entrada padrão e espera o processo sair; se não sair em 2 s, encerra.
- **Medido aqui (sem login)**: resposta de `initialize` em 0,07 s; `account/rateLimits/read` volta com erro `-32600` "codex account authentication required to read rate limits"; `account/read` volta com `account: null` e `requiresOpenaiAuth: true`.

## R4. Do resultado ao estado

| O que o Codex respondeu | `Outcome` | Estado |
|---|---|---|
| `rateLimits` com pelo menos uma janela | `Read` | `ok` |
| `rateLimits` sem `primary` nem `secondary` | `NothingMeasured` | `none` |
| erro JSON-RPC na leitura e `account/read` com `account: null` | `AuthFailed` | `needsAuth` |
| erro JSON-RPC com conta presente e mensagem com "401", "unauthorized", "authentication", "refresh token" ou "sign in" (login vencido ou revogado) | `AuthFailed` | `needsAuth` |
| erro JSON-RPC com conta presente e "429" ou "too many requests" na mensagem | `RateLimited(None)` | `backoff` (15 min) |
| outro erro JSON-RPC (rede, servidor, `-32601` de Codex antigo), processo que sai antes, saída sem nenhuma resposta válida, 20 s sem resposta | `Failed` | `error` ou `stale` |
| Codex CLI não encontrado | `NotInstalled` (novo) | `none` (`notInstalled`) |

A ordem importa: primeiro a conta (`account/read`), depois as palavras de login, e só então o "429". A mensagem medida sem login, "codex account authentication required to read rate limits", contém "rate limits"; por isso o trecho "rate limit" sozinho não é usado. O `account/read` só é enviado depois de um erro JSON-RPC, nunca depois de tempo limite ou saída ilegível. No log, cada tentativa guarda só um motivo curto e fixo (`-`, `abrir`, `tempo`, `saiu`, `ilegivel`, `formato`, `rpc`), nunca a mensagem do Codex. A mensagem e a resposta de `account/read` são classificadas e descartadas dentro de `codex/rpc.rs`. O `account/read` espera no máximo 5 s; sem resposta, o erro é classificado só pela mensagem.

`rateLimitReachedType` (o usuário estourou a cota) não é erro de leitura: a janela vem com 100%, e o anel mostra isso.

O reconhecimento de "429" e de login vencido pela mensagem é uma hipótese: o protocolo não tem código próprio para isso. Fica isolado em `codex/response.rs`, com testes das duas mensagens (a medida sem login e uma de limite), e é revisto se aparecer no log real.

**Desvio do princípio III (Retry-After)**: o app-server não informa prazo de espera. O AI Notch espera o padrão de 15 min, com o mesmo crescimento até 24 h da spec 003. Registrado na Verificação da Constituição do plano.

## R5. Janelas e nomes

- `primary` e `secondary` são as janelas. `windowDurationMins` dá o nome: 300 → "Sessão atual (5 h)"; 10.080 → "Semana"; de 40.000 a 46.000 (cerca de um mês) → "Mês"; outro valor → "Janela de N h" ou "Janela de N dias"; nulo → "Limite".
- `usedPercent` é inteiro; `resetsAt` vem em segundos e vira ms; nulo = "reinício não informado".
- O anel usa `primary`; sem ela, `secondary`.
- `planType` vira "Plano Free", "Plano Plus", "Plano Pro" e assim por diante; `unknown`, ausente ou fora da regra da spec 003 (até 20 letras e números), sem plano.
- Percentual acima de 100 é mostrado como 100%, como no Claude; negativo é ilegível.
- `rateLimitsByLimitId`, `credits`, `individualLimit`, `rateLimitResetCredits`, `rateLimitUpsell`, `accountId` e `spendControlReached` são ignorados (fora de escopo; `accountId` nunca é guardado).

## R6. Memória e tempo do Codex aberto

- **Medido aqui (Linux, sem login)**: o processo nativo do Codex ocupa cerca de 89 MB enquanto está aberto e responde em menos de 0,1 s.
- **Decisão**: a meta de 50 MB vale para o AI Notch. O Codex aberto é medido à parte e informado no PR com o pico somado (AI Notch + Codex), como sugerido em 27/12. Como ele fica aberto menos de 2 s a cada 5 min, não muda a memória do AI Notch parado.
- **A medir no Windows (quickstart, Cenário E)**: pico somado e tempo da leitura com login.

## R7. Processo escondido e seguro

- Aberto com `CREATE_NO_WINDOW`, sem herdar console, e com a saída de erro em `Stdio::null()` (pode ter dados da conta, e um pipe que ninguém lê trava o processo).
- **Tempo total**: 20 s de leitura e até 2 s para o Codex sair sozinho antes de ser encerrado (no máximo 22 s por tentativa).
- **Riscos aceitos**: o processo entra no job logo depois de aberto; um filho criado nesse instante escaparia (o `codex.cmd` leva milissegundos para abrir o Node). Se o Windows recusar o job, a leitura segue só com o encerramento direto do processo.
- **Encerramento garantido**: o processo entra num Job Object do Windows com `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. Fechar o job (tempo limite, fim da leitura ou o AI Notch saindo de qualquer jeito, até pelo Gerenciador de Tarefas) encerra o Codex e os filhos dele, incluindo o `node` do caminho pelo `codex.cmd`. Usa o `windows-sys` que já está no projeto, com os recursos `Win32_System_JobObjects` e `Win32_System_Threading`. `kill_on_drop` fica como reforço fora do Windows (testes). Argumentos fixos: só `app-server`. Ambiente herdado do usuário, para respeitar `CODEX_HOME`.
- Linha da saída padrão com mais de 1 MB é tratada como ilegível. Nenhuma linha vai para o log.
- O tipo que lê `account/read` só tem `account` (presente ou nulo) e `requiresOpenaiAuth`; e-mail, `userId` e `workspaceRouting` não são lidos.
- **Escrita indireta no login**: o AI Notch não lê nem escreve o `auth.json`, mas o Codex que ele abre pode renovar o login e regravar esse arquivo, que é o mesmo do app de desktop. É o comportamento normal do Codex, igual a abrir o CLI no terminal, e é a leitura que fazemos do princípio I (o app não escreve credencial). O risco de duas renovações ao mesmo tempo deslogarem o app de desktop é o que o SC-003 mede em 3 dias.

## R8. Dois provedores no notch e no card

- **Notch**: Claude primeiro, como na spec 003 (inclusive "Sem dados" e "Claude não conectado"). O Codex só aparece quando tem algo a mostrar (`ok`, `stale`, `backoff`, `needsAuth`); em `none` ou `error` sem leitura não ocupa espaço. Sem leitura, `backoff` mostra o texto "Codex aguardando" e `needsAuth` mostra "!" com "Codex". Um resultado do Claude é anunciado assim que fica pronto, sem esperar o Codex.
- **Símbolo**: só quando os dois provedores aparecem, o símbolo do provedor fica no centro do anel e o nome dele entra no rótulo acessível (sem o Codex, o notch e o card ficam iguais aos da v0.3.1). O símbolo desenhado com a cor do texto do tema: um balão de conversa para o Claude e chaves `{ }` para o Codex. São símbolos genéricos, sem logotipo, com `aria-hidden`; o nome do provedor vai no `aria-label` do anel e do "!" ("Login do Codex necessário").
- **Princípio VII**: o símbolo é do provedor, não do tema, como o logotipo de um app. A cor e o tamanho vêm do tema. Registrado como exceção no plano; a spec 004 pode deixar o tema trocar o símbolo.
- **Card**: um por IA (esclarecimento de 28/12). O card mostra só o provedor do anel sob o mouse; ao passar para o outro anel, troca sem fechar. No ícone ou entre os anéis, fica o último provedor. Título real (`h2`) e `aria-labelledby`; o rótulo do card diz "Consumo do Claude" ou "Consumo do Codex". A medição de altura e o crescimento da janela continuam como na spec 003 (R11).
- **Configurações**: uma linha por provedor; antes da primeira leitura, "Codex: lendo..." .

## R9. Laço comum

- `providers.rs` roda um provedor de cada vez (Claude e depois Codex; um Codex lento atrasa o Claude no máximo 20 s, bem abaixo dos 5 min), a cada 30 s confere quem está na hora (regra de 5 min por provedor) e emite `provider://changed` com o retrato de quem mudou. Nunca há duas leituras do Codex ao mesmo tempo, porque o laço é sequencial.
- O Claude não muda de comportamento: os testes da spec 003 continuam valendo.

## R11. O que mudou na implementação

- **Codex falso**: em vez de um pacote à parte, o próprio executável de teste do Rust se chama de novo com `AI_NOTCH_FAKE_CODEX` e responde com as fixtures. Nunca entra no instalador e nunca abre o Codex real.
- **Caminho confirmado no Windows (T001)**: `%APPDATA%\npm\codex.ps1` (com `codex.cmd` ao lado), codex-cli 0.180.0. O executável nativo fica em `node_modules\@openai\codex\node_modules\@openai\codex-win32-x64\vendor\x86_64-pc-windows-msvc\bin\codex.exe`; o app vai direto a ele, com as mesmas variáveis que o `codex.cmd` passaria (`CODEX_MANAGED_BY_NPM`, `CODEX_MANAGED_PACKAGE_ROOT`).
- **Arquivo de estado e log**: mesmos nomes da spec 003 para o Claude (`claude.json`, `claude-tentativas.log`); o Codex ganha `codex.json` e `codex-tentativas.log`, com linhas como `1767000000000 ok motivo=-` ou `... falha motivo=tempo`.
- **Antes da primeira leitura**: o retrato vem com `status: none` e `noneReason: null`. O notch mostra o nome do app só quando nenhum provedor tem algo a mostrar.

- **Revisão de QA do código (27/12/2026)**: dois bloqueadores corrigidos. O aviso do Claude esperava o Codex terminar (agora sai logo depois de cada provedor, com teste), e o anel e o card do Claude mudavam mesmo sem Codex (agora só mudam com os dois). Também: palavras de login mais estritas, `account/read` com espera de 5 s, dados da conta descartados dentro do `rpc`, PATH do registro com nova tentativa quando o texto expandido cresce, `NotInstalled` mantém a espera de um 429 e o teste de FR-002 varre todo o código.
- **Revisão de segurança (27/12/2026)**: nenhum achado com confiança alta.

## R10. Revisão de QA (27/12/2026)

A revisão dos documentos, antes do código, encontrou 7 bloqueadores. Todos foram resolvidos nos documentos:

- "rate limit" pegava o erro de sem login: a ordem agora é conta, palavras de login e só então "429" (R4).
- Login vencido com conta presente, erro de rede e Codex antigo ganharam fixture e estado (R4, T002).
- Desvio do `Retry-After` registrado no plano.
- Encerramento garantido por Job Object, inclusive dos filhos e com o app morto (R7, T009).
- Testes citados para FR-003, FR-004, FR-007, FR-008, SC-005, `stale` aos 15 min e FR-017 (tasks.md).
- Valores-sentinela de e-mail e conta, conferidos em arquivo, log, evento e erro (T002, T010).

Também entraram: Codex falso fora do instalador, PATH relido do registro, pedidos do servidor e linhas não JSON ignorados, `NotInstalled` sem apagar a leitura, aviso sobre `codex logout` no quickstart e acessibilidade por provedor no anel e no card.
