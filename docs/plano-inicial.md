# AI Notch: plano do zero com Claude Code e instalável Windows

_Versão de 20/12/2026. Status: proposta em estudo; nada aqui foi implementado ainda._

## Resumo

- **Decidido (por você):** construir do zero, sem fork, como estudo e item de portfólio. O CodeNotch fica só como referência de comportamento. Repositório: rodrigo-seixas/ai-notch.
- **Proposta de stack:** Tauri 2 com interface em React + TypeScript (a mesma do seu portfólio) e uma camada fina de Rust. Instalador NSIS, auto-update pelo plugin do Tauri e distribuição pelo GitHub Releases, tudo gerado por GitHub Actions.
- **Proposta de harness:** o próprio repositório carrega o seu “jeito de construir com IA”: CLAUDE.md, skills de SDD, subagentes especializados (incluindo um de QA, que é o seu diferencial), hooks como guardrails e MCPs para GitHub e documentação. O harness é metade do case de portfólio.
- **Ponto de atenção mais importante:** a assinatura de código. Como pessoa física no Brasil, você não é elegível ao Azure Artifact Signing, que é o caminho barato. Para uso pessoal e portfólio, publique sem assinatura e explique o aviso do SmartScreen. Assinatura vira decisão só se o app ganhar usuários. **Atualização de 26/12/2026:** decidido que a assinatura é obrigatória antes do lançamento (ver a seção 3).
- **MVP proposto:** um “walking skeleton” com um provedor só (Claude), já com instalador e auto-update funcionando. A parte que é nova para você (o instalável) entra no primeiro ciclo, não no último.

## Parte 1: como funciona um app instalável para Windows

Até aqui, seus projetos são sites: você faz deploy na Vercel e o usuário só abre uma URL. Um app instalável inverte isso. Você gera um arquivo, o usuário baixa e roda no computador dele, e o seu código passa a ter acesso a arquivos, janelas e processos da máquina. Isso traz cinco problemas que um site não tem.

### 1. Empacotamento: transformar código em executável

Um app desktop moderno costuma ser uma interface web (HTML, CSS, JS) dentro de uma janela nativa, mais um processo “backend” com acesso ao sistema.

|  | Tauri 2 | Electron |
| --- | --- | --- |
| Interface | Web (React, etc.) no WebView2, que já vem no Windows | Web, com um Chromium inteiro embutido |
| Backend | Rust | Node.js (TypeScript) |
| Tamanho do instalador | Poucos MB (cerca de 3 a 10) | 80 a 150 MB |
| Memória | Baixa | Alta |
| Curva para você | Rust é novo; dá para manter o backend fino | Tudo em TypeScript; curva menor |
| Janela tipo notch (sem borda, transparente, sempre no topo) | Suportado | Suportado |

**Recomendação (proposta):** Tauri 2. O notch fica aberto o dia todo, então leveza importa. O CodeNotch para Windows é Tauri, o que te dá uma referência real para comparar. E “aprendi Rust o suficiente para um app de produção” é uma história melhor no portfólio. O risco é a curva de Rust; mitigue mantendo a lógica dos provedores o mais simples possível e usando os plugins oficiais do Tauri.

### 2. Instalador: como o app chega na máquina

O Tauri gera dois formatos de instalador no Windows:

- **NSIS (.exe):** instala por usuário, sem pedir administrador, e é o formato que o auto-update usa com mais naturalidade. É o recomendado para você.
- **MSI (WiX):** instala para a máquina toda, comum em empresas que distribuem software por política. Você não precisa dele agora.

O instalador também cuida de atalho no menu Iniciar, de desinstalação pelo Painel de Controle e de baixar o WebView2 se a máquina não tiver.

### 3. Assinatura de código e SmartScreen: por que o Windows desconfia

O Windows verifica quem publicou um executável. Um arquivo **sem assinatura** baixado da internet mostra a tela “O Windows protegeu o computador”, e o usuário precisa clicar em “Mais informações” e “Executar assim mesmo”. É o que acontece hoje com o CodeNotch.

Assinar resolve parte disso, mas não tudo: o SmartScreen trabalha por **reputação**, que cresce com o tempo e com downloads assinados pela mesma identidade. Desde 2024, nem o certificado EV dá mais reputação instantânea.

| Opção | Custo | Para você |
| --- | --- | --- |
| Sem assinatura | Grátis | **Recomendado para o MVP.** Aviso do SmartScreen, explicado no README |
| Azure Artifact Signing | Cerca de US$ 9,99/mês | Não elegível: pessoa física só nos EUA e Canadá |
| Certificado OV (DigiCert, Sectigo etc.) | US$ 150 a 300/ano, chave em token ou HSM na nuvem | Só se o app ganhar usuários de fora |
| Certificado EV | US$ 400+/ano | Não vale mais a pena para reputação |
| SignPath Foundation | Grátis | Para projetos open source que se qualificam. Vale tentar se o repositório for público |
| Microsoft Store | Conta grátis para pessoa física desde 2025 | Pacote MSIX é reassinado pela Microsoft e não mostra SmartScreen. O Tauri não gera MSIX nativamente, então é um passo extra |

**Decisão de 26/12/2026 (Rodrigo):** a assinatura passa a ser **prioridade obrigatória antes do lançamento**, com spec própria. Motivo: nos testes da spec 002, o Chrome passou a bloquear o download do instalador como "arquivo perigoso", sem opção visível de manter. Isso é pior que o aviso do SmartScreen: para um usuário novo, o download simplesmente não acontece. Caminhos a avaliar na spec, nesta ordem: SignPath Foundation (grátis para open source; o repositório já é público), Microsoft Store (MSIX) e certificado OV. O Azure Artifact Signing continua fora (pessoa física no Brasil não é elegível). Enquanto isso, os testes seguem sem assinatura.

Um detalhe que confunde: o auto-update do Tauri tem **outra** assinatura, separada da do Windows. Você gera um par de chaves seu, grátis, e o app só aceita atualizações assinadas com a sua chave privada. Isso protege contra alguém trocar o instalador no meio do caminho, e é obrigatório para o updater funcionar.

### 4. Auto-update: como o app se atualiza sozinho

1. Ao publicar uma versão, o build gera o instalador, a assinatura do updater e um arquivo `latest.json` com versão, notas e URL de download.
2. O app, ao abrir (ou a cada X horas), lê o `latest.json` de uma URL fixa, por exemplo o último release do GitHub.
3. Se a versão é maior, ele baixa, confere a assinatura com a chave pública embutida e instala.

Para o portfólio, isso mostra que você entende ciclo de vida de software instalado, e não só deploy contínuo.

### 5. Distribuição: GitHub Releases + GitHub Actions

- Você cria uma tag (por exemplo `v0.1.0`).
- Um workflow com a action oficial do Tauri (`tauri-action`) compila no runner Windows, gera o instalador NSIS, assina o update, cria o release e anexa os arquivos e o `latest.json`.
- O README aponta para `releases/latest/download/AI-Notch-Setup.exe`, um link que nunca muda.

Nada disso precisa de servidor seu. Vercel não entra aqui, a não ser para uma landing page opcional.

### O que é específico de um app tipo notch

- **Janela:** sem borda, transparente, sempre no topo, que deixa o clique passar quando não está em hover, e que lida com vários monitores e escalas de DPI diferentes. Aqui mora a maior parte do trabalho de UI.
- **Bandeja do sistema (tray), início com o Windows e instância única:** há plugins oficiais do Tauri para os três.
- **Credenciais:** o app lê tokens de outras ferramentas (Claude, Codex, Copilot). Regra de ouro herdada do CodeNotch: só leitura, nunca gravar no arquivo da ferramenta, nunca mandar token para fora do endpoint oficial, nunca logar token. O que for seu (por exemplo, uma chave que você digitar) fica no Gerenciador de Credenciais do Windows.
- **Atividade em tempo real:** o Claude Code tem hooks que podem avisar um servidor local do app quando uma sessão começa a trabalhar ou espera você. É o mesmo recurso de hooks que você vai usar no harness, o que fecha um ciclo bonito para o case.

## Parte 2: o harness do projeto (skills, agentes, hooks e MCP)

A ideia é que o repositório não tenha só o código, mas também o “sistema operacional” com que você e o Claude Code constroem. Tudo fica versionado em `CLAUDE.md` e `.claude/`, e isso vira evidência concreta no portfólio.

### Como cada peça entra no ciclo SDD

| Fase do SDD | Peça | O que faz neste projeto |
| --- | --- | --- |
| Sempre | **CLAUDE.md** (até \~200 linhas) | Stack, comandos de build e teste, estrutura de pastas, regras de credencial, “toda feature começa por `specs/NNN-nome/`” |
| Especificar | **Spec Kit** (você já usa) + skill `/spec-provider` | Template de spec para um provedor novo: fonte da credencial, endpoint, formato de resposta, estados de erro, fixtures |
| Pesquisar | **Subagente `provider-researcher`** | Investiga como um CLI expõe o consumo (docs, código aberto do CLI, o CodeNotch como referência) e devolve só um resumo para a spec, sem poluir o contexto principal |
| Planejar | **Agente Plan** (já vem no Claude Code) | Quebra a spec em plano e tasks |
| Implementar | **Hooks PostToolUse** | Depois de cada edição, roda `cargo fmt`, `clippy`, lint e testes do TypeScript e devolve os erros para o Claude corrigir |
| Proteger | **Hook PreToolUse** | Bloqueia o Claude de ler os arquivos reais de credencial (`.claude/.credentials.json`, `.codex/auth.json`, `.grok/auth.json`) durante o desenvolvimento. Ele trabalha só com fixtures. Guardrail aplicado, não pedido |
| Testar | **Subagente `qa-engineer`** | Seu diferencial de QA virando agente: escreve casos de teste a partir dos critérios de aceitação, cobre estados de erro (401, 429, sem rede, token expirado) e roda checks de acessibilidade na interface |
| Revisar | **Skill `/code-review` e `/security-review`** (já vêm no Claude Code) + **Claude Code GitHub Action** | Revisão de cada PR, com foco em tratamento de credenciais |
| Lançar | **Skill `/release`** | Checklist: subir versão, changelog, tag, conferir que o workflow gerou instalador e `latest.json` |
| Documentar | **Skill `/case-log`** | Ao fechar cada spec, registra métricas e decisões num arquivo que alimenta o case do portfólio |

### MCPs úteis

- **GitHub** (ou o `gh` CLI): issues, board e PRs, no mesmo fluxo que você usa no CS-Mate.
- **Documentação atualizada** (Context7 ou Microsoft Learn): Tauri 2 e APIs do Windows mudam rápido, e isso evita código baseado em versão antiga.
- **Playwright** ou Claude in Chrome: testar a interface do notch no navegador, já que ela é web, antes de empacotar.

Um MCP **seu**, como extensão futura (fora do MVP): o próprio AI Notch expor um servidor MCP local com “quanto de cota me resta”. Assim o Claude Code consegue consultar o próprio consumo antes de começar uma tarefa grande. É um diferencial forte de portfólio, mas só depois do MVP.

### Como vira história de portfólio

O case não é “fiz um app”. É “como um PM sênior estrutura um produto construído com agentes, com rigor de QA”. Estrutura sugerida, no seu formato Problema → Estratégia → Decisões → Impacto:

- **Problema:** quem usa vários assistentes de IA não sabe quanto de cota resta em cada um, e as ferramentas existentes são pouco personalizáveis e frágeis.
- **Estratégia:** SDD com agentes, um harness versionado e um walking skeleton que já entrega o instalável no primeiro ciclo.
- **Decisões:** Tauri em vez de Electron, sem assinatura no MVP, guardrails por hook, padrão de provedor plugável.
- **Impacto (métricas para coletar desde o dia 1):** tempo de spec até release, tempo para adicionar um provedor novo com a skill, número de PRs e quanto foi feito por agente, cobertura de testes, tamanho do instalador e uso de memória, e bugs encontrados pelo agente de QA antes do merge.

Para o portfólio, publicar o harness (as skills e os agentes) como um plugin do Claude Code reutilizável é um segundo artefato que mostra a especialização em IA.

## Parte 3: MVP em tasks pequenas

**Hipótese:** consigo construir e distribuir um app desktop com agentes, e ele substitui o CodeNotch para o meu uso diário de Claude.

> **Atualização de 24/12/2026:** a personalização do notch passou a ser o principal diferencial do produto (princípio VII da constituição). O levantamento e o novo plano de specs estão em [personalizacao.md](personalizacao.md). Onde este plano diz que temas ficam fora do MVP, vale o novo plano.

**Escopo do MVP:** um provedor (Claude), notch com um anel e hover, tray, instalador NSIS, auto-update e release automático. **Fora do MVP:** Codex, Copilot e Grok (entram como specs seguintes, um de cada vez), temas, modo barra de tarefas, atividade em tempo real, MCP próprio, assinatura de código.

### Fase 0: fundação do harness (cerca de 1 dia)

1. Criar o repositório ai-notch com README, licença e a estrutura `specs/`.
2. Escrever o CLAUDE.md com stack, comandos e regras de credencial.
3. Criar o hook que bloqueia a leitura dos arquivos reais de credencial e testar que ele bloqueia.
4. Criar o subagente `qa-engineer` e a skill `/spec-provider`.

### Fase 1: walking skeleton instalável (spec 001)

5. Spec 001: “app vazio que instala, abre na bandeja e se atualiza”, com critérios de aceitação.
6. Gerar o projeto Tauri 2 com React + TypeScript e rodar em modo dev.
7. Ícone na bandeja com “Sair” e instância única.
8. Gerar as chaves do updater e configurar o plugin de update.
9. Workflow do GitHub Actions com `tauri-action`, disparado por tag, que publica o instalador NSIS e o `latest.json`.
10. Publicar a v0.1.0, instalar pelo link do README e passar pela tela do SmartScreen.
11. Publicar a v0.1.1 e confirmar que o app instalado se atualiza sozinho.

### Fase 2: o notch (spec 002)

12. Spec 002: janela do notch (sem borda, transparente, sempre no topo, presa na borda superior).
13. Componente do anel com percentual e cores por faixa (normal, atenção, crítico), testado com dados falsos.
14. Hover com as janelas de limite e o horário de reset.
15. Lembrar a posição e o monitor entre reinícios.

### Fase 3: primeiro provedor (spec 003, Claude)

16. Spec 003 com o subagente de pesquisa: de onde vem a credencial, qual endpoint, formato da resposta, estados de erro.
17. Leitor do Claude contra fixtures (resposta ok, 401, 429, sem rede, token expirado), escrito antes da integração real.
18. Polling com intervalo mínimo de 5 minutos e backoff em 429.
19. Ligar o leitor ao anel, rodar com a sua conta real e publicar a v0.2.0.
20. Usar por uma semana, registrar no `/case-log` e decidir a próxima spec (Codex, Copilot, Grok ou temas).

## Perguntas em aberto

- Repositório público ou privado? Público habilita a SignPath Foundation e dá mais visibilidade no portfólio. Privado protege enquanto ainda está cru.
- Tauri ou Electron? A recomendação é Tauri, mas a decisão é sua, e muda o quanto de Rust você vai aprender.
- Nome final: “AI Notch” é provisório? A licença MIT do CodeNotch não cobre nome, então evite algo parecido com “CodeNotch”.

## Anexo: a stack explicada para não técnicos

Pense no app como um restaurante. O **salão** é o que o cliente vê (mesas, decoração, cardápio). A **cozinha** faz o trabalho pesado e o cliente nunca vê.

- **Salão = interface:** o notch, os anéis, as cores, a tela de configurações.
- **Cozinha = backend:** lê os arquivos de login do Claude e do Codex no computador, consulta a internet de 5 em 5 minutos e guarda as configurações.

**React + TypeScript (o salão).** É com isso que a interface é desenhada. É a mesma tecnologia do portfólio, então componentes, Tailwind e testes funcionam igual. O notch é, na prática, uma pequena página web.

**Rust (a cozinha).** É a linguagem da parte que conversa com o Windows. A proposta é mantê-la fina: ler um arquivo, fazer uma chamada à internet, guardar um segredo. Os plugins oficiais do Tauri já trazem quase tudo pronto (bandeja, iniciar com o Windows, atualização).

**Tauri 2 (o prédio).** Junta salão e cozinha num programa instalável. Coloca a "página web" numa janela de verdade do Windows (sem borda, transparente, sempre por cima) e gera o instalador. Ele não leva um navegador junto: usa o motor que já vem no Windows (o mesmo do Edge), por isso o instalador fica com poucos MB.

**Por que não Electron?** O Electron (usado no VS Code e no Slack) usa o mesmo salão em React e a cozinha também em TypeScript, mas carrega um Chrome inteiro dentro do app.

| | Tauri | Electron |
|---|---|---|
| Tamanho do instalador | ~5 MB | ~100 MB |
| Memória com o app aberto | baixa | alta |
| Linguagem da cozinha | Rust (nova) | TypeScript (já conhecida) |

Para um app que fica aberto o dia inteiro, leveza pesa. Por isso a recomendação é o Tauri.

**Outros nomes do plano**

- **NSIS:** o assistente de instalação (Avançar, Avançar, Concluir) que o Tauri gera. Instala sem pedir administrador.
- **GitHub Releases:** a "prateleira" onde fica o instalador para download, no próprio repositório.
- **GitHub Actions:** o "robô" que, quando uma versão nova é marcada, monta o instalador e coloca na prateleira.
- **Auto-update:** o app instalado consulta a prateleira e se atualiza sozinho quando há versão nova.

**No dia a dia:** o papel continua sendo escrever a spec, quebrar em tasks e revisar com olhar de QA. O Claude escreve o React e o Rust; de Rust, basta entender o suficiente para ler um PR e perguntar "isso trata o erro de token expirado?".

## Fontes

- [Claude Code: visão geral das extensões](https://code.claude.com/docs/en/features-overview) (CLAUDE.md, skills, subagentes, hooks, MCP, plugins)
- [Tauri 2: assinatura de código no Windows](https://v2.tauri.app/pt-br/distribute/sign/windows/)
- [Tauri 2: instalador Windows](https://v2.tauri.app/ja/distribute/windows-installer/)
- [Microsoft: opções de assinatura de código](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)
- [Microsoft: reputação do SmartScreen](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation)
- [Microsoft Store: registro grátis para pessoa física](https://blogs.windows.com/windowsdeveloper/2025/09/10/free-developer-registration-for-individual-developers-on-microsoft-store/)
- [Release com GitHub Actions para Tauri 2](https://dev.to/tomtomdu73/ship-your-tauri-v2-app-like-a-pro-github-actions-and-release-automation-part-22-2ef7)
- Referência de comportamento: [vinzdg/codenotch](https://github.com/vinzdg/codenotch), pasta windows/
