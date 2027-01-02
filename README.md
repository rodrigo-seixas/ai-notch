# AI Notch

**Quanto da cota de cada IA você já usou, sempre à vista, num notch na borda da tela do Windows.**

[![Versão](https://img.shields.io/github/v/release/rodrigo-seixas/ai-notch?label=vers%C3%A3o)](https://github.com/rodrigo-seixas/ai-notch/releases/latest)
[![CI](https://github.com/rodrigo-seixas/ai-notch/actions/workflows/ci.yml/badge.svg)](https://github.com/rodrigo-seixas/ai-notch/actions/workflows/ci.yml)
[![Licença MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-blue)](LICENSE)

![O notch no topo da tela com o consumo de cinco IAs. O mouse passa pelos anéis e abre os detalhes; depois o notch troca de forma e vai para a lateral.](docs/imagens/ai-notch.gif)

_Demonstração feita com a interface do app e dados de exemplo._

### [Baixar para Windows 10 e 11](https://github.com/rodrigo-seixas/ai-notch/releases/latest/download/AI-Notch-Setup.exe)

Grátis, de código aberto, sem conta e sem senha de administrador. Veja os [passos da instalação](#instalação-windows-10-e-11).

## Por que existe

Quem trabalha com mais de um assistente de IA descobre o limite da pior forma: no meio de uma tarefa. Cada serviço mostra o consumo num lugar diferente, e é preciso parar para procurar. O AI Notch junta tudo num indicador só e diz também **quando a cota reinicia**.

## O que ele faz

- **Cinco IAs num lugar só.** A cor do anel muda quando a cota está acabando.
- **Detalhes ao passar o mouse.** Cada janela de uso, o plano e a hora em que ela reinicia.
- **Do seu jeito.** Seis formas, seis opções de animação, tamanho, opacidade, qualquer borda da tela, sempre visível ou escondido até você passar o mouse.
- **Sai da frente.** Some sozinho quando um jogo, um vídeo ou uma apresentação está em tela cheia.
- **Honesto.** Dado antigo aparece como antigo, e falta de dado nunca vira zero.
- **Leve.** De 8 a 13 MB de memória em repouso com as cinco IAs e de 42 a 56 MB durante as leituras (medido na 1.0.1).

| Personalize a aparência | Escolha as IAs e a ordem |
|---|---|
| ![Configurações, seção Aparência, com a pré-visualização ao vivo e as seis formas](docs/imagens/aparencia.png) | ![Configurações, seção Provedores, com as cinco IAs, o estado, a coluna No notch e a ordem](docs/imagens/provedores.png) |

## IAs compatíveis

O AI Notch usa o programa oficial que você já tem instalado e com login feito.

| IA | O que precisa estar instalado |
|---|---|
| Claude | Claude Code, no Windows ou no WSL |
| Codex | Codex CLI |
| Grok | Grok Build |
| GitHub Copilot | Copilot CLI |
| Gemini | Antigravity CLI (`agy`) |

Para parar de acompanhar uma IA, desmarque **No notch** em Configurações → Provedores: ela sai do notch e o app para de ler o consumo dela.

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

O app procura versões novas sozinho e avisa quando houver uma para instalar. Para não consultar o GitHub, desligue em Configurações → Sobre → **Procurar atualizações automaticamente**; aí a atualização é pelo download na [página de releases](https://github.com/rodrigo-seixas/ai-notch/releases).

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

Sem servidor próprio e sem estatísticas de uso. O login do Claude vai só ao endereço oficial da Anthropic. O consumo das outras IAs é pedido ao programa oficial de cada uma, sem ler o login delas. O app também consulta o GitHub para procurar versões novas, e dá para desligar. Detalhes em [PRIVACY.md](PRIVACY.md).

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

Para saber mais: as [specs](specs) de cada versão, o [plano inicial](docs/plano-inicial.md), a [personalização](docs/personalizacao.md) e os [princípios do projeto](.specify/memory/constitution.md).

## Licença

[MIT](LICENSE). Os ícones das IAs e do menu vêm de projetos abertos, listados em [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). As marcas Claude, Codex, GitHub Copilot, Grok e Gemini pertencem aos seus donos; o AI Notch não tem ligação com eles e usa os ícones só para identificar cada serviço.
