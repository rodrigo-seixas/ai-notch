# ai-notch
Acompanhe seus tokens de forma simples e personalizável

## Status

Versão 1.0, a primeira oficial. Um notch na borda da tela mostra quanto da cota do Claude, do Codex, do Grok, do GitHub Copilot e do Gemini (pelo Antigravity CLI) você já usou e quando ela reinicia. O notch pode ficar sempre visível ou escondido na borda, tem formas (pílula, cartão, gota, furo na tela, dividido e líquido), efeitos, tamanho e tema personalizáveis, e um card com os detalhes de cada IA.

- Personalização do notch (o diferencial do projeto): [docs/personalizacao.md](docs/personalizacao.md)

- Plano completo (stack, instalável Windows, harness com Claude Code e MVP em tasks): [docs/plano-inicial.md](docs/plano-inicial.md)
- Princípios do projeto: [.specify/memory/constitution.md](.specify/memory/constitution.md)
- Guia para agentes de IA: [CLAUDE.md](CLAUDE.md)

## Instalação (Windows 10 e 11)

1. Baixe o instalador: [AI-Notch-Setup.exe](https://github.com/rodrigo-seixas/ai-notch/releases/latest/download/AI-Notch-Setup.exe). O link sempre aponta para a versão mais recente.
2. Execute o arquivo. A instalação é só para o seu usuário e não pede senha de administrador.
3. Antes de instalar, o instalador mostra o resumo da [política de privacidade](PRIVACY.md) e a licença.
4. O Windows pode mostrar a tela azul "O Windows protegeu o computador" (SmartScreen). Clique em **Mais informações** e depois em **Executar assim mesmo**.
5. O AI Notch abre como um ícone na bandeja do sistema, perto do relógio. Passe o mouse para ver a versão; clique para abrir o menu e use **Sair** para fechar.

### Por que o SmartScreen avisa

Por enquanto o instalador não tem assinatura de código. Depois do lançamento, o projeto vai pedir a assinatura gratuita para código aberto da SignPath Foundation (veja a política abaixo). O aviso só diz que o arquivo é pouco baixado; não indica vírus. O código é aberto e o instalador é gerado pelo GitHub Actions a partir deste repositório, então dá para conferir o que roda. Mesmo depois de assinado, as primeiras versões ainda podem ter aviso, porque o certificado novo começa sem reputação.

### Deixar o ícone sempre visível

O Windows esconde ícones novos na seta "^" da bandeja. Para fixar o AI Notch:

- **Windows 11:** Configurações → Personalização → Barra de tarefas → Outros ícones da bandeja do sistema → ative **AI Notch**.
- **Windows 10:** arraste o ícone de dentro da seta "^" para a barra de tarefas, ou vá em Configurações → Personalização → Barra de tarefas → Selecionar quais ícones aparecem na barra de tarefas.

### Atualizações

O app procura versões novas sozinho e avisa quando houver uma para instalar. Para não consultar o GitHub, desligue em Configurações → **Procurar atualizações automaticamente**; aí a atualização é pelo download na [página de releases](https://github.com/rodrigo-seixas/ai-notch/releases).

## Política de assinatura de código

Assinatura de código gratuita fornecida pela [SignPath.io](https://about.signpath.io), com certificado da [SignPath Foundation](https://signpath.org).

> Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

_Situação em 28/12/2026: o pedido de adesão será feito depois do lançamento; até lá, as versões saem sem assinatura._

Papéis:

| Papel | Quem |
|---|---|
| Autores (commits confiáveis) | [Rodrigo Seixas](https://github.com/rodrigo-seixas) |
| Revisores (revisam toda mudança de fora) | [Rodrigo Seixas](https://github.com/rodrigo-seixas) |
| Aprovadores (aprovam cada assinatura) | [Rodrigo Seixas](https://github.com/rodrigo-seixas) |

Só versões geradas pelo GitHub Actions a partir deste repositório são assinadas, e cada uma é aprovada à mão antes da assinatura.

## Privacidade

O AI Notch envia o login do Claude só ao endereço oficial da Anthropic, pede o consumo do Codex ao próprio Codex instalado (sem ler o login dele) e consulta o GitHub para procurar versões novas (dá para desligar). Detalhes em [PRIVACY.md](PRIVACY.md).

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

[MIT](LICENSE). Os ícones das IAs e do menu vêm de projetos abertos, listados em [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). As marcas Claude, Codex, GitHub Copilot, Grok e Gemini pertencem aos seus donos; o AI Notch não tem ligação com eles e usa os ícones só para identificar cada serviço.
