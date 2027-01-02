# Plano de Implementação: Consumo do Gemini no notch

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2027-01-02 | **Spec**: [spec.md](./spec.md)

## Resumo

O Gemini entra como quinto provedor, lido pelo Antigravity CLI. Diferente do Codex, do Grok e do Copilot, não há conversa JSON-RPC: o app roda `agy usage --json`, que responde e sai sozinho. Junto vem a escolha do Rodrigo de mostrar todas as IAs no notch, sem "+N".

## Contexto Técnico

- Rust (Tauri 2), React 19 + TypeScript. Sem dependência nova.
- Testes: `cargo test` com um `agy` falso (o próprio executável de teste, como no Copilot) e Vitest.
- Plataforma: Windows 10/11. O `winget` instala o atalho `agy.exe` em `%LOCALAPPDATA%\Microsoft\WinGet\Links`; o instalador em PowerShell, em `%LOCALAPPDATA%\agy\bin`.

## Verificação da Constituição

- Credenciais: o app não lê nem envia o login do Google; um teste procura no código nomes do arquivo de login e de endpoints internos do Google. ✓
- Estados: os seis estados valem com fixtures sintéticas em `tests/fixtures/gemini/`. ✓
- Dado ausente nunca vira 0%: sem balde do Gemini, "sem medição"; fração fora de 0–1, erro. ✓
- Log: só motivos curtos e fixos; nada do que o CLI escreve. ✓
- Documentação em português. ✓

## Decisões

- **R1 Processo**: `cli_rpc::run_to_end` roda o comando escondido, sem entrada, no mesmo Job Object e com o mesmo tempo limite; lê a saída normal e a de erro, cada uma limitada a 1 MiB, só na memória.
- **R2 Formato**: `command.data.groups` (ou `groups` na raiz). Só baldes `gemini-*`; `5h` vira a janela `five_hour` ("5 h") e `weekly` vira `seven_day` ("Semana"), para valer a regra de anel e anel de fora do Claude. Reinício em 1970 é "não informado".
- **R3 Erros**: sem JSON com `groups`, o texto é classificado por palavras (login, login vencido, limite, CLI antigo); o motivo no log é fixo.
- **R4 Todas as IAs**: `MAX_ROWS` e `MAX_PARTS` passam a ser o número de IAs do app (5); o "+N" sai do frontend. Cada IA a mais cresce a Pílula e a Gota o mesmo que a terceira cresceu.
- **R5 Lista do notch**: `NOTCH_PROVIDERS`, a ordem dos provedores e o tipo `ProviderId` ganham o Gemini no fim; IA nova entra ligada.

## Estrutura

```text
src-tauri/src/cli_rpc.rs                       # run_to_end
src-tauri/src/gemini/{mod,locate,run,response,fixtures}.rs
src-tauri/src/{provider,providers,preferences,placement,lib}.rs
src/notch/{Notch.tsx,parts.ts,provider.ts,usageText.ts,providerLogos.ts,fixtures.ts,gemini.test.tsx}
tests/fixtures/gemini/, tests/fixtures/notch-rows-cases.json
PRIVACY.md, README.md, THIRD-PARTY-NOTICES.md, src-tauri/windows/instalador-aviso.txt
```
