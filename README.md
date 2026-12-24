# ai-notch
Acompanhe seus tokens de forma simples e personalizável

## Status

Fase 0 do plano (fundação do harness). Ainda não há app para instalar.

- Plano completo (stack, instalável Windows, harness com Claude Code e MVP em tasks): [docs/plano-inicial.md](docs/plano-inicial.md)
- Princípios do projeto: [.specify/memory/constitution.md](.specify/memory/constitution.md)
- Guia para agentes de IA: [CLAUDE.md](CLAUDE.md)

## Como o projeto é construído

Com Spec-Driven Development pelo [GitHub Spec Kit](https://github.com/github/spec-kit) e Claude Code. O repositório carrega o próprio harness:

| Peça | Onde | Para quê |
|---|---|---|
| Constituição | `.specify/memory/constitution.md` | Princípios e gates de qualidade de toda feature |
| Guia do agente | `CLAUDE.md` | Stack, fluxo e regras que o Claude Code lê em toda sessão |
| Hook de credenciais | `.claude/hooks/block-credentials.mjs` | Impede que agentes leiam as credenciais reais durante o desenvolvimento |
| Subagente de QA | `.claude/agents/qa-engineer.md` | Confere critérios de aceitação, estados de erro e acessibilidade |
| Skill `/spec-provider` | `.claude/skills/spec-provider/` | Prepara a spec de um novo provedor de consumo |
| Skills do Spec Kit | `.claude/skills/speckit-*` | Ciclo spec → plan → tasks → implement |

## Licença

[MIT](LICENSE)
