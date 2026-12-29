# Plano de Implementação: Consumo do Grok no notch

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

**Nota**: este documento é preenchido pelo comando `/speckit-plan`. Toda a documentação do projeto é em português (Brasil).

## Resumo

Colocar o Grok no notch, depois do Claude e do Codex, sem tocar no login do Grok. A cada 5 minutos no máximo, o Rust abre o Grok Build instalado (`grok agent stdio`) escondido e faz só dois pedidos JSON-RPC: `initialize`, sem oferecer arquivos nem terminal, e `_x.ai/billing`. Nenhuma sessão é aberta e nada é pedido ao modelo. Depois fecha o processo. O formato da resposta fica num único arquivo (`grok/response.rs`). A parte do processo escondido, que era só do Codex, passa para `cli_rpc.rs` e serve aos dois. O frontend trata o Grok com as regras do Codex: só aparece quando tem algo a mostrar.

## Contexto Técnico

**Linguagem/Versão**: Rust estável (edição 2024), TypeScript 6, React 19

**Dependências principais**: nenhuma nova. Mesmo `tokio::process`, `windows-sys` (Job Object e registro) e `serde_json` da spec 005; datas com o `time` que já existe.

**Armazenamento**: `<app_data_dir>/providers/grok.json` (última leitura e prazos, sem e-mail, equipe nem identificador) e `grok-tentativas.log` (horário, tipo e código). O AI Notch não lê nada da pasta de dados do Grok.

**Testes**: `cargo test` com um Grok falso (o próprio executável de teste, chamado de novo com `AI_NOTCH_FAKE_GROK`), que responde com as fixtures de `tests/fixtures/grok/`, demora, sai com erro ou falha se receber um método fora de `initialize` e `_x.ai/billing`; testes puros do interpretador; Vitest para o terceiro anel, o card e os textos. A conta real só na validação do Rodrigo (princípio II).

**Plataforma alvo**: Windows 10 e 11

**Tipo de projeto**: app desktop (Tauri)

**Metas de desempenho**: as mesmas da spec 005. O Grok aberto pelo app fica aberto só durante a leitura, com tempo limite de 20 s.

**Restrições**: o AI Notch não lê o login nem a pasta do Grok e não chama o endereço interno da xAI; o processo recebe só `agent stdio`; nada da saída do Grok vai para log; e-mail, equipe, saldo pré-pago e identificadores são descartados na leitura (o tipo nem tem esses campos)

**Escala/Escopo**: 3 provedores, 1 conta cada, 3 histórias, 14 tarefas

## Verificação da Constituição

*GATE: precisa passar antes da pesquisa da Fase 0 e ser reavaliado depois do design da Fase 1.*

| Princípio | Como esta feature atende | Status |
|---|---|---|
| I. Credenciais só leitura | O AI Notch não lê nem escreve credencial do Grok. O próprio Grok Build usa e renova o login, como no terminal ([R1](research.md#r1-caminho-pelo-cli)) | ✅ `/security-review` obrigatória (processo externo e dados de conta na resposta) |
| II. Fixtures antes da integração | Grok falso com 15 respostas sintéticas antes da conta real; o formato veio da sonda no Windows do Rodrigo | ✅ |
| III. Honestidade do dado | Mesmos seis estados; sem percentual é "sem medição", nunca 0%; acima de 100 aparece 100 | ✅ |
| IV. Leveza e simplicidade | Sem dependência nova; processo só durante a leitura; o código do processo é o mesmo do Codex | ✅ |
| V. Qualidade | Cada falha do processo e cada formato tem teste | ✅ |
| VI. Rastreabilidade | Decisões em research.md; sonda em `scripts/grok-billing-probe.ps1` | ✅ |
| VII. Personalização | Anel e card do Grok usam o mesmo tema | ✅ |

**Reavaliação depois do design**: sem violações. O método `_x.ai/billing` não é documentado pela xAI: isolado em `grok/rpc.rs` e `grok/response.rs`, e uma mudança vira `error` com o motivo `formato` no log, nunca um número errado.

## Estrutura do Projeto

### Documentação (desta feature)

```text
specs/012-provedor-grok/
├── spec.md
├── plan.md                    # este arquivo
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/grok-agent-stdio.md
├── checklists/requirements.md
└── tasks.md
docs/pesquisa-provedor-grok.md   # saída do /spec-provider
scripts/grok-billing-probe.ps1   # sonda usada no Windows
```

### Código-fonte (raiz do repositório)

```text
src-tauri/src/
├── cli_rpc.rs          # novo: processo escondido + JSON-RPC (saiu de codex/rpc.rs)
├── codex/rpc.rs        # usa cli_rpc
├── grok/
│   ├── mod.rs          # attempt → locate → rpc → response → Outcome
│   ├── locate.rs       # grok.exe / grok.cmd no PATH do registro
│   ├── rpc.rs          # initialize + _x.ai/billing
│   ├── response.rs     # único lugar que conhece o formato
│   └── fixtures.rs     # só testes
├── provider.rs         # notch_rows: Grok com a regra do Codex
└── providers.rs        # ORDER com o Grok
src/notch/
├── provider.ts         # PROVIDER_ORDER e isCliProvider
├── usageText.ts        # textos do Grok
├── Notch.tsx           # Grok com a regra do Codex
└── grok.test.tsx
tests/fixtures/grok/     # respostas sintéticas
tests/fixtures/notch-rows-cases.json  # casos do Grok
```

**Decisão de estrutura**: o Grok copia a forma do Codex (spec 005) e reaproveita o processo escondido. Copilot, quando vier, entra do mesmo jeito.

## Acompanhamento de Complexidade

Sem violações a justificar.
