# Plano de Implementação: Consumo do Claude no notch

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-26 | **Spec**: [spec.md](./spec.md)

**Nota**: este documento é preenchido pelo comando `/speckit-plan`. Toda a documentação do projeto é em português (Brasil).

## Resumo

Ligar o notch ao consumo do Claude. Um módulo Rust lê o login do Claude Code (só leitura), valida o token e consulta o endpoint interno de consumo a cada 5 minutos no máximo, respeitando `Retry-After`. Uma máquina de estados pura decide o estado do provedor (`ok`, `stale`, `needsAuth`, `backoff`, `error`, `none`) e o que mostrar; o frontend só desenha o anel e o card a partir de um retrato sem segredos. O formato da resposta fica num único arquivo (`claude/response.rs`). O card abre ampliando a própria janela do notch, sem segunda janela, para caber na meta de memória e abrir em menos de 300 ms. O instalador ganha um gancho NSIS de uma linha para avançar sozinho.

## Contexto Técnico

**Linguagem/Versão**: Rust estável (edição 2024), TypeScript 6, React 19

**Dependências principais**: `reqwest` 0.13 como dependência direta (já está no projeto, puxada pelo `tauri-plugin-updater`; mesma versão, sem binário extra: [R2](research.md#r2-cliente-http)); `time` 0.3 como dependência direta, para datas ISO 8601 e HTTP-date (também já está no projeto, puxada pelo updater e pelo notification: [R6](research.md#r6-datas)). Nenhum plugin novo e nenhuma biblioteca nova no binário.

**Armazenamento**: `<app_data_dir>/providers/claude.json` com a última leitura e o prazo de `backoff` (sem token, sem e-mail; gravação atômica). Credencial lida de `%USERPROFILE%\.claude\.credentials.json` ou `%CLAUDE_CONFIG_DIR%\.credentials.json`, nunca gravada.

**Testes**: `cargo test` com fixtures em `tests/fixtures/claude/` (credencial, respostas, máquina de estados com relógio injetado, servidor HTTP falso local, feito com `std::net` só nos testes, para 200/401/403/429/500/tempo esgotado); Vitest (anel, faixas, card, textos de estado, posição do card); quickstart no Windows com a conta real só depois dos testes passarem (princípio II)

**Plataforma alvo**: Windows 10 e 11

**Tipo de projeto**: app desktop (Tauri)

**Metas de desempenho**: continuar abaixo de 50 MB e 1% de CPU parado; card em menos de 300 ms; no máximo 1 requisição a cada 5 minutos

**Restrições**: token nunca sai do Rust (o frontend não recebe token, e-mail nem conteúdo do arquivo); token só para `https://api.anthropic.com`; nada fixo no visual (princípio VII)

**Escala/Escopo**: 1 provedor, 1 conta, 4 histórias, cerca de 35 tarefas

## Verificação da Constituição

*GATE: precisa passar antes da pesquisa da Fase 0 e ser reavaliado depois do design da Fase 1.*

| Princípio | Como esta feature atende | Status |
|---|---|---|
| I. Credenciais só leitura | Leitura com `std::fs::read` e mais nada; sem refresh; emissor validado pelo prefixo do token e pelo host fixo; token não vai ao frontend nem a logs (R1, R3) | ✅ `/security-review` obrigatória |
| II. Fixtures antes da integração | Todas as respostas exigidas viram fixtures e testes antes do teste com a conta real (T-fases 2 e 3) | ✅ |
| III. Honestidade do dado | Seis estados explícitos; ausente nunca é 0%; idade visível; 5 min de intervalo mínimo; `Retry-After` persistido (R4) | ✅ |
| IV. Leveza e simplicidade | Sem plugin novo; `reqwest` já presente; card na mesma janela; laço dorme entre leituras | ✅ |
| V. Qualidade | Critério de cada task aponta para FR/história; estados de erro testados primeiro; percentual sempre em texto; contraste das faixas validado | ✅ |
| VI. Rastreabilidade | Decisões em research.md; métricas de memória e de intervalo no PR | ✅ |
| VII. Personalização | Cores e limites das faixas e aparência do card no tema (seção opcional `usage`, com padrão) | ✅ |

**Reavaliação depois do design**: sem violações. O endpoint é interno: isolado em `claude/response.rs` (restrição da constituição).

## Estrutura do Projeto

### Documentação (desta feature)

```text
specs/003-provedor-claude/
├── spec.md
├── pesquisa-provedor.md   # saída do /spec-provider
├── plan.md                # este arquivo
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── provider-snapshot.md   # evento e comando entre Rust e frontend
│   ├── claude-usage.md        # formato lido do Claude (credencial e resposta)
│   └── theme-usage.md         # seção `usage` do tema
└── tasks.md
```

### Código-fonte (raiz do repositório)

```text
src-tauri/
├── src/
│   ├── provider.rs            # estados, retrato (Snapshot), máquina pura, persistência
│   ├── claude/
│   │   ├── mod.rs             # laço de leitura e ligação com o Tauri
│   │   ├── credentials.rs     # leitura e validação do login (só leitura)
│   │   ├── response.rs        # ÚNICO lugar que conhece o formato da resposta
│   │   └── client.rs          # requisição HTTP, Retry-After, tempo limite
│   ├── theme.rs               # + seção usage
│   ├── notch_window.rs        # + ampliar/encolher para o card
│   └── settings_window.rs     # + linha de estado do Claude
├── windows/hooks.nsh          # instalador avança sozinho (FR-018)
└── tauri.conf.json            # + bundle.windows.nsis.installerHooks
src/
├── notch/
│   ├── Ring.tsx (+teste)      # anel SVG e percentual
│   ├── UsageCard.tsx (+teste) # card de detalhes
│   ├── usageText.ts (+teste)  # textos de estado, idade e reinício
│   └── Notch.tsx              # mostra anel e estado
└── settings/Settings.tsx      # + linha do Claude
tests/fixtures/claude/         # fixtures sintéticas
```

**Decisão de estrutura**: o provedor genérico (`provider.rs`) separado do Claude (`claude/`) prepara Codex, Copilot e Grok sem antecipar código deles (YAGNI: só o tipo de estado e o retrato são genéricos).

## Controle de Complexidade

Nenhuma violação a justificar.
