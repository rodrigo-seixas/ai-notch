# Plano de Implementação: Consumo do Copilot no notch

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2027-01-01 | **Spec**: [spec.md](./spec.md)

## Resumo

O Copilot entra como quarto provedor, no mesmo molde do Grok (spec 012): o app abre o Copilot CLI escondido (`copilot --headless --no-auto-update --stdio`), pede `account.getQuota` e encerra o processo. A diferença é o transporte: mensagens com cabeçalho `Content-Length` (como o LSP), em vez de uma linha por mensagem.

## Contexto Técnico

- Rust (Tauri 2), React 19 + TypeScript. Sem dependência nova.
- Testes: `cargo test` com um Copilot falso (o próprio executável de teste, como no Grok) e Vitest.
- Plataforma: Windows 10/11. O npm instala `copilot.cmd`, `copilot.ps1` e, às vezes, `copilot.exe`; o app usa `.exe` ou `.cmd`.

## Verificação da Constituição

- Credenciais: o app não lê nem envia login do Copilot nem do `gh`; um teste procura no código nomes de arquivos de login e do endpoint interno. ✓
- Estados: os seis estados valem com fixtures sintéticas em `tests/fixtures/copilot/`. ✓
- Dado ausente nunca vira 0%: cota ilimitada ou sem cota vira "sem medição". ✓
- Documentação em português. ✓

## Decisões

- **R1 Transporte**: `cli_rpc` ganha `send_framed`, `wait_framed_response` e `next_framed`; o processo escondido, o tempo limite e o Job Object continuam os mesmos.
- **R2 Argumentos**: os do SDK oficial em Node (`--headless --no-auto-update --stdio`). Sem `--no-auto-update`, o CLI procura atualização ao iniciar.
- **R3 Anel**: as janelas saem na ordem créditos premium, chat, sugestões de código; a primeira vai no anel. Com o chat no anel (Free), as sugestões vão no anel de fora (`Reading::outer_window`), escolha do Rodrigo.
- **R4 Reinício**: `resetDate` até 1 minuto depois da leitura vale como não informado (o Free devolve a hora da consulta). O card diz "reinicia no mês que vem".
- **R5 Lista do notch**: `NOTCH_PROVIDERS` e a ordem dos provedores ganham o Copilot no fim; a regra de IA nova (ligada) continua.

## Estrutura

```text
src-tauri/src/cli_rpc.rs            # mensagens com cabeçalho
src-tauri/src/copilot/{mod,locate,rpc,response,fixtures}.rs
src-tauri/src/{provider,providers,preferences,lib}.rs
src/notch/{Notch.tsx,provider.ts,usageText.ts,UsageCard.tsx,fixtures.ts,copilot.test.tsx}
tests/fixtures/copilot/
PRIVACY.md, src-tauri/windows/instalador-aviso.txt, README.md
```
