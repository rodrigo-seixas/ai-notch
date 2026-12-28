# Modelo de dados: Consumo do Codex no notch

Reaproveita o modelo da spec 003 ([data-model](../003-provedor-claude/data-model.md)). Só as diferenças estão aqui.

## Provedor (`provider`)

`"claude" | "codex"`. Cada provedor tem a própria `ProviderMachine`, o próprio arquivo `providers/<id>.json` e o próprio log `<id>-tentativas.log`.

## Motivo de `none` (`NoneReason`)

`notConnected` (Claude sem login), `nothingMeasured` (nenhuma janela informada) e **`notInstalled`** (novo: Codex CLI não encontrado).

## Resultado de uma tentativa (`Outcome`)

Ganha `NotInstalled`: não conta para o intervalo mínimo de 5 min (não houve consulta) e só é registrado no log quando muda. Diferente do `NoLogin`, **não apaga a leitura guardada**: um PATH passageiro não perde o histórico, e o card mostra a mensagem de instalação no lugar das janelas.

## Leitura do Codex (`Reading`)

| Campo | Origem (contracts/codex-app-server.md) | Regra |
|---|---|---|
| `windows[]` | `rateLimits.primary`, `rateLimits.secondary` | `id` = `primary` ou `secondary`; nome por `windowDurationMins` (research.md R5); `percent` = `usedPercent`; `resets_at` = `resetsAt` × 1000 ou nulo |
| `plan` | `rateLimits.planType` | "Plano {Nome}"; `unknown` ou ausente → nulo |
| `fetched_at` | relógio do app | ms |

Janela do anel: `primary`; sem ela, `secondary`. `expired` como na spec 003 (v0.3.1).

## Conta do Codex (só em memória, só depois de um erro)

| Campo | Origem | Uso |
|---|---|---|
| `has_account` | `account/read` → `account != null` | `false` → `needsAuth` |

E-mail, `userId`, plano da conta e `workspaceRouting` não são lidos.

## Processo do Codex (`CodexProcess`, só durante a leitura)

| Regra | Valor |
|---|---|
| Argumentos | só `app-server` (ou `cmd.exe /d /c codex.cmd app-server` sem executável nativo) |
| Tempo limite total | 20 s |
| Espera para sair depois da resposta | 2 s, depois encerra |
| Instâncias ao mesmo tempo | 1 |
| Janela | nenhuma (`CREATE_NO_WINDOW`) |
| Encerramento | Job Object com `KILL_ON_JOB_CLOSE` (leva os filhos junto) |
