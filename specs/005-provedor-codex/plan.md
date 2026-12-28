# Plano de Implementação: Consumo do Codex no notch

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

**Nota**: este documento é preenchido pelo comando `/speckit-plan`. Toda a documentação do projeto é em português (Brasil).

## Resumo

Colocar o Codex no notch, ao lado do Claude, sem tocar no login do Codex. A cada 5 minutos no máximo, o Rust abre o Codex CLI instalado (`codex app-server`) escondido e conversa com ele por JSON-RPC na entrada e na saída padrão: `initialize` com o nome do AI Notch, `account/rateLimits/read` e, só quando a leitura falha, `account/read` para saber se há login. Depois fecha o processo. O formato da resposta fica num único arquivo (`codex/response.rs`). A máquina de estados da spec 003 passa a atender dois provedores. O frontend recebe um retrato por provedor e mostra dois anéis no notch e duas seções no card.

## Contexto Técnico

**Linguagem/Versão**: Rust estável (edição 2024), TypeScript 6, React 19

**Dependências principais**: nenhuma nova. O processo do Codex é aberto com `tokio::process` (o recurso `process` do `tokio` entra no `Cargo.toml`, sem crate novo) e preso num Job Object com o `windows-sys` que já existe (recursos novos `Win32_System_JobObjects`, `Win32_System_Threading` e `Win32_System_Registry`). JSON com o `serde_json` que já existe.

**Armazenamento**: `<app_data_dir>/providers/codex.json` (última leitura e prazos, sem e-mail nem identificador de conta) e `codex-tentativas.log` (horário, tipo e código). O AI Notch não lê nada da pasta `.codex`.

**Testes**: `cargo test` com um Codex falso (um pacote só de teste em `src-tauri/tests/fake-codex/`, fora do instalador, que lê JSONL e responde com as fixtures de `tests/fixtures/codex/`, demora, sai com erro ou falha se receber um método fora da lista); os testes injetam o caminho e um `CODEX_HOME` temporário, e com testes puros do interpretador; Vitest para dois anéis, card com duas seções e textos. Teste com a conta real só no fim (princípio II).

**Plataforma alvo**: Windows 10 e 11

**Tipo de projeto**: app desktop (Tauri)

**Metas de desempenho**: AI Notch abaixo de 50 MB e 1% de CPU parado; o Codex aberto pelo app fica aberto menos de 2 s por leitura (medido aqui: 0,08 s sem login) e tem o pico de memória medido e documentado à parte ([R6](research.md#r6-memória-e-tempo-do-codex-aberto))

**Restrições**: o AI Notch não lê `auth.json` nem o Gerenciador de Credenciais; o processo recebe só o argumento `app-server`; nada da saída do Codex vai para log; e-mail e identificador de conta são descartados na leitura (o tipo nem tem esses campos)

**Escala/Escopo**: 2 provedores, 1 conta cada, 3 histórias, 21 tarefas

## Verificação da Constituição

*GATE: precisa passar antes da pesquisa da Fase 0 e ser reavaliado depois do design da Fase 1.*

| Princípio | Como esta feature atende | Status |
|---|---|---|
| I. Credenciais só leitura | O AI Notch não lê nem escreve credencial do Codex. O próprio Codex usa e pode renovar o login (escrita indireta, a mesma de abrir o CLI no terminal; [R7](research.md#r7-processo-escondido-e-seguro)) | ✅ `/security-review` obrigatória (processo externo e dados de conta na resposta) |
| II. Fixtures antes da integração | Codex falso com as fixtures de todos os estados antes da conta real | ✅ |
| III. Honestidade do dado | Mesmos seis estados e regras do Claude (incluindo "—" depois do reinício); ausente nunca é 0% | ✅ com desvio: o Codex não informa `Retry-After`, então a espera é o padrão de 15 min com crescimento até 24 h ([R4](research.md#r4-do-resultado-ao-estado)) |
| IV. Leveza e simplicidade | Sem dependência nova; processo só durante a leitura; mesma máquina de estados | ✅ com a ressalva de memória de [R6](research.md#r6-memória-e-tempo-do-codex-aberto) |
| V. Qualidade | Cada falha do processo (ausente, lento, erro, saída ilegível) tem teste | ✅ |
| VI. Rastreabilidade | Decisões em research.md; medição de 3 dias pelo log (SC-003) | ✅ |
| VII. Personalização | Anel e card do Codex usam o mesmo tema; o símbolo de cada provedor usa a cor e o tamanho do tema | ✅ com exceção: o desenho do símbolo é do provedor, não do tema ([R8](research.md#r8-dois-provedores-no-notch-e-no-card)) |

**Reavaliação depois do design**: sem violações. O protocolo do app-server é oficial, mas marcado como experimental em partes: isolado em `codex/response.rs` e `codex/rpc.rs`.

## Estrutura do Projeto

### Documentação (desta feature)

```text
specs/005-provedor-codex/
├── spec.md
├── plan.md                # este arquivo
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── provider-snapshot.md   # retrato com vários provedores (muda o da spec 003)
│   └── codex-app-server.md    # o que o AI Notch envia e lê do Codex
├── checklists/requirements.md
└── tasks.md
docs/pesquisa-provedor-codex.md  # saída do /spec-provider
```

### Código-fonte (raiz do repositório)

```text
src-tauri/
├── src/
│   ├── provider.rs            # + NoneReason::NotInstalled; retrato com o id do provedor
│   ├── providers.rs           # laço comum: um provedor por vez, eventos e comandos
│   ├── claude/                # sem mudança de comportamento; passa a usar o laço comum
│   ├── codex/
│   │   ├── mod.rs             # tentativa do Codex e ligação com o laço
│   │   ├── locate.rs          # acha o Codex CLI no PATH (codex.exe ou instalação do npm)
│   │   ├── rpc.rs             # processo escondido, JSONL, tempo limite de 20 s
│   │   └── response.rs        # ÚNICO lugar que conhece o formato da resposta
│   ├── notch_window.rs        # sem mudança
│   └── settings_window.rs     # + linha do Codex
├── tests/fake-codex/          # Codex falso, pacote só de teste (não entra no instalador)
src/
├── notch/
│   ├── Ring.tsx               # + símbolo do provedor no centro do anel
│   ├── ProviderGlyph.tsx      # símbolos genéricos (balão e chaves)
│   ├── UsageCard.tsx          # uma seção por provedor
│   ├── usageText.ts           # textos com o nome do provedor
│   └── Notch.tsx              # um anel por provedor
└── settings/Settings.tsx      # + linha do Codex
tests/fixtures/codex/          # respostas sintéticas do app-server
```

**Decisão de estrutura**: o laço sai de `claude/mod.rs` para `providers.rs`, porque agora são dois provedores com a mesma regra de intervalo, eventos e persistência. Cada provedor só implementa "fazer uma tentativa e devolver um `Outcome`".

## Controle de Complexidade

| Item | Por que é necessário | Alternativa mais simples rejeitada porque |
|---|---|---|
| Abrir um processo externo a cada 5 min | Única forma oficial de ler o consumo do Codex sem tocar no login | Ler `auth.json` e chamar o endereço interno: zona cinzenta dos termos e login que vence (decisão do Rodrigo, 27/12/2026) |
| Pacote de teste `fake-codex` | Testar processo lento, que sai com erro e que responde lixo, sem o Codex real | Simular só o interpretador não testa tempo limite, encerramento e processo ausente |
