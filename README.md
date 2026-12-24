# ai-notch
Acompanhe seus tokens de forma simples e personalizável

## Status

Em construção: spec 001 (esqueleto instalável). Por enquanto o app é só um ícone na bandeja do Windows, com a versão e a opção "Sair". O notch e o consumo das IAs vêm nas próximas specs.

- Personalização do notch (o diferencial do projeto): [docs/personalizacao.md](docs/personalizacao.md)

- Plano completo (stack, instalável Windows, harness com Claude Code e MVP em tasks): [docs/plano-inicial.md](docs/plano-inicial.md)
- Princípios do projeto: [.specify/memory/constitution.md](.specify/memory/constitution.md)
- Guia para agentes de IA: [CLAUDE.md](CLAUDE.md)

## Instalação (Windows 10 e 11)

1. Baixe o instalador: [AI-Notch-Setup.exe](https://github.com/rodrigo-seixas/ai-notch/releases/latest/download/AI-Notch-Setup.exe). O link sempre aponta para a versão mais recente.
2. Execute o arquivo. A instalação é só para o seu usuário e não pede senha de administrador.
3. O Windows pode mostrar a tela azul "O Windows protegeu o computador" (SmartScreen). Clique em **Mais informações** e depois em **Executar assim mesmo**.
4. O AI Notch abre como um ícone na bandeja do sistema, perto do relógio. Passe o mouse para ver a versão; clique para abrir o menu e use **Sair** para fechar.

### Por que o SmartScreen avisa

O instalador não tem assinatura de código. A assinatura custa caro para um projeto pessoal e o serviço barato da Microsoft (Artifact Signing) ainda não aceita pessoas físicas no Brasil. O aviso só diz que o arquivo é pouco baixado; não indica vírus. O código é aberto e o instalador é gerado pelo GitHub Actions a partir deste repositório, então dá para conferir o que roda.

### Deixar o ícone sempre visível

O Windows esconde ícones novos na seta "^" da bandeja. Para fixar o AI Notch:

- **Windows 11:** Configurações → Personalização → Barra de tarefas → Outros ícones da bandeja do sistema → ative **AI Notch**.
- **Windows 10:** arraste o ícone de dentro da seta "^" para a barra de tarefas, ou vá em Configurações → Personalização → Barra de tarefas → Selecionar quais ícones aparecem na barra de tarefas.

### Atualizações

O app procura versões novas sozinho e avisa quando houver uma para instalar.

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
