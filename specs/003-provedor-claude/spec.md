# Especificação da Feature: Consumo do Claude no notch

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-26

**Status**: Rascunho revisado (esclarecimento de 26/12/2026 incorporado)

**Entrada**: descrição do usuário: "Spec 003 do AI Notch: o primeiro provedor, Claude. O notch mostra num anel quanto da cota do Claude já foi usado, e ao passar o mouse abre um card com as janelas de limite e quando cada uma reinicia. O app lê o login que o Claude Code já guardou no computador, só leitura, e diz claramente quando o dado está velho, quando o login expirou ou quando o provedor pediu para esperar. Junto, um ajuste pequeno no instalador: avançar sozinho para a tela final quando a instalação termina. Fora de escopo: outros provedores, várias contas do Claude, renovar o login, atividade em tempo real. Ver docs/plano-inicial.md (Fase 3) e specs/003-provedor-claude/pesquisa-provedor.md."

## Contexto

As specs 001 e 002 entregaram um app instalável, que se atualiza sozinho, com um notch leve (23 MB parado) e personalizável por tema. Mas o notch ainda não mostra nenhum dado. Esta é a feature que dá razão ao produto: ver, sem abrir nada, quanto da cota do Claude já foi usado e quando ela volta.

O Claude não tem uma API pública de consumo para assinantes. O dado vem de um endpoint interno, o mesmo que o comando `/usage` do Claude Code consulta, com o login que o Claude Code já guardou no computador ([pesquisa](pesquisa-provedor.md)). Isso torna o leitor a parte mais frágil do app, e é por isso que os estados de erro são o centro desta spec, não um detalhe (constituição, princípios II e III).

## Esclarecimentos

### Sessão 2026-12-26

- P: O que acontece quando o login do Claude Code expira? O Rodrigo usa o Claude Code pelo terminal (CLI) neste Windows? → R: Sim, usa o CLI, que mantém o login em dia. O app só lê e, com o login expirado, mostra "Abra o Claude Code para entrar de novo"; renovar por conta própria fica para uma spec futura, se fizer falta no uso.

### Sessão 2026-12-27

- **Correção da premissa acima**: o Rodrigo usa o Claude 90% do tempo no app de desktop (e um pouco no celular), não no terminal. O login do Claude Code vence em poucas horas sem uso do CLI, então o login vencido é o caso comum, não a exceção. Confirmado no Windows em 27/12: AI Notch e CodeNotch ficaram sem dado até o Claude Code ser aberto. Detalhes e alternativas em research.md R12.
- P: Com o login vencido, o que o notch mostra? → R (v0.3.1): o último percentual, esmaecido, com um "!" no lugar de "Login". Quando passa o horário de reinício de uma janela (5 h ou semanal), o número dela vira "—". O card mostra as janelas antigas esmaecidas e "Lido há X h. Abra o Claude Code para atualizar."
- P: O AI Notch pode ter um login próprio do Claude? → R: Não. Os termos do Claude Code não permitem que apps de terceiros ofereçam login do Claude.ai nem guardem credenciais ou tokens de sessão (research.md R12).

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Ver o consumo do Claude no anel (Prioridade: P1)

Com o Claude Code logado no computador, o usuário olha para o notch e vê um anel com o percentual já usado da janela atual de 5 horas do Claude, com o número escrito ao lado. A cor do anel muda conforme o uso se aproxima do limite.

**Por que esta prioridade**: é o valor central do produto. Sem isso, o notch é só um enfeite.

**Teste independente**: com uma resposta sintética de 37% na janela de 5 horas, o notch mostra o anel com cerca de um terço preenchido e o texto "37%".

**Cenários de Aceitação**:

1. **Dado** o Claude Code logado e uma leitura com 37% na janela de 5 horas, **Quando** o notch está visível, **Então** o anel mostra 37% preenchido e o texto "37%" aparece ao lado.
2. **Dado** uma leitura de 75%, **Quando** o notch é desenhado, **Então** o anel usa a cor de atenção do tema; com 92%, a cor crítica; abaixo de 70%, a cor normal. O percentual em texto aparece sempre, porque a cor não pode ser o único sinal.
3. **Dado** o app aberto, **Quando** o consumo muda no servidor, **Então** o anel se atualiza na próxima leitura, que acontece no máximo a cada 5 minutos.
4. **Dado** o computador saindo da suspensão, **Quando** a rede volta, **Então** o app faz uma leitura assim que o intervalo mínimo de 5 minutos desde a última tentativa permitir.

---

### História de Usuário 2 - Ver os detalhes ao passar o mouse (Prioridade: P1)

Ao passar o mouse sobre o notch, abre um card com cada janela de limite que o Claude informou (5 horas, semanal e, quando existirem, semanal por modelo), com o percentual de cada uma e quando ela reinicia. O card também diz há quanto tempo o dado foi lido.

**Por que esta prioridade**: o anel diz "quanto"; o card diz "até quando". Saber que a cota volta em 40 minutos muda a decisão de começar uma tarefa grande agora.

**Teste independente**: com uma resposta sintética que tem 5 horas (37%, reinicia às 14:30) e semanal (12%, reinicia na segunda), passar o mouse no notch mostra as duas linhas com percentual e horário.

**Cenários de Aceitação**:

1. **Dado** uma leitura com as janelas de 5 horas e semanal, **Quando** o usuário passa o mouse sobre o notch, **Então** abre um card com uma linha por janela: nome ("Sessão atual (5 h)", "Semana"), percentual em texto, uma barra e "reinicia em 2 h 15 min (às 14:30)", no horário local.
2. **Dado** uma leitura que também traz janelas semanais por modelo (por exemplo, Opus e Sonnet), **Quando** o card abre, **Então** essas janelas aparecem como linhas extras; janelas que vieram vazias não aparecem.
3. **Dado** o card aberto, **Quando** o mouse sai do notch e do card, **Então** o card fecha.
4. **Dado** o notch perto de uma borda da tela, **Quando** o card abre, **Então** ele aparece inteiro dentro da área visível, do lado que couber.
5. **Dado** uma janela sem horário de reinício informado, **Quando** o card abre, **Então** a linha mostra o percentual e "reinício não informado", sem inventar horário.
6. **Dado** o card aberto, **Então** o rodapé mostra "Lido há N min" e o plano da assinatura, quando informado (por exemplo, "Plano Max"), e nunca mostra token, e-mail ou identificador da conta.

---

### História de Usuário 3 - Entender quando o dado não é confiável (Prioridade: P1)

Quando o app não consegue ler o consumo, o notch diz isso em vez de mostrar um número errado. O usuário entende se o dado está velho, se precisa fazer login de novo, se o Claude pediu para esperar ou se o Claude Code nem está instalado.

**Por que esta prioridade**: um número errado é pior que nenhum número. Se o notch mostrar "12%" quando o usuário está em 95%, ele perde a confiança no produto (princípio III).

**Teste independente**: com cada resposta sintética de erro, o notch e o card mostram o estado e a mensagem previstos na tabela de estados.

**Cenários de Aceitação**:

1. **Dado** nenhuma leitura bem-sucedida há mais de 15 minutos, mas com uma leitura antiga guardada, **Quando** o notch é desenhado, **Então** o anel aparece esmaecido com o último percentual, e o card diz "Dado de N min atrás: não consegui atualizar" (estado `stale`).
2. **Dado** o login expirado no arquivo do Claude Code, ou uma resposta 401 ou 403, **Quando** o app tenta ler, **Então** o notch mostra o último percentual esmaecido com um ícone de alerta, e o card mostra as janelas antigas esmaecidas e "Lido há X h. Abra o Claude Code para atualizar." (estado `needsAuth`, v0.3.1). Sem nenhuma leitura guardada, o notch mostra só o alerta e "Login", e o card diz "Login do Claude expirado. Abra o Claude Code para entrar de novo." Uma janela cujo horário de reinício já passou mostra "—" no lugar do número. Um token já vencido nunca é enviado.
3. **Dado** uma resposta 429 com `Retry-After`, **Quando** o app recebe a resposta, **Então** ele não tenta de novo antes do prazo, mesmo se for reaberto, e o card diz "O Claude pediu para esperar. Nova tentativa às HH:MM." (estado `backoff`). Se houver leitura anterior, o anel continua com ela, esmaecido.
4. **Dado** falha de rede, tempo esgotado, erro 5xx ou resposta que não dá para entender, **Quando** não há leitura anterior, **Então** o notch mostra o estado de erro com o texto "Sem dados" e o card explica "Não consegui ler o consumo do Claude. Nova tentativa em 5 min." (estado `error`). Com leitura anterior, vale o cenário 1.
5. **Dado** que não existe login do Claude Code no computador (arquivo ausente ou sem login do Claude), **Quando** o app abre, **Então** o notch mostra "Claude não conectado" e o card explica "Entre no Claude Code para ver seu consumo aqui." (estado `none`), sem tentar acessar a internet.
6. **Dado** uma resposta válida em que todas as janelas vieram vazias, **Quando** o app lê, **Então** o notch não mostra 0%: mostra "Sem medição" e o card explica "O Claude não informou nenhuma janela de limite para esta conta." (estado `none`).
7. **Dado** qualquer estado de erro, **Então** nenhuma mensagem, log ou tela mostra o token, o conteúdo do arquivo de credencial ou o e-mail do usuário.

---

### História de Usuário 4 - Instalar sem clique desnecessário (Prioridade: P3)

Ao terminar a instalação, o instalador vai direto para a tela final ("Concluindo a instalação", com "Abrir o AI Notch"), sem parar na tela "Instalação concluída" esperando um clique em "Próximo".

**Por que esta prioridade**: é um atrito pequeno, notado no teste da v0.2.0, e barato de resolver. Vai junto neste pacote a pedido do Rodrigo.

**Teste independente**: rodar o instalador gerado pelo CI e ver que, no fim da cópia dos arquivos, ele passa sozinho para a tela final.

**Cenários de Aceitação**:

1. **Dado** o instalador em execução, **Quando** a cópia dos arquivos termina sem erro, **Então** ele avança sozinho para a tela final.
2. **Dado** uma falha durante a instalação, **Quando** ela acontece, **Então** o instalador continua parando na tela de detalhes, para o usuário ver o erro.
3. **Dado** uma atualização automática (modo silencioso), **Quando** ela roda, **Então** o comportamento continua o da spec 001.

---

### Casos de Borda

- **Arquivo de credencial sendo escrito pelo Claude Code na hora da leitura:** a leitura falha uma vez; o app tenta de novo na próxima janela, sem trocar para `needsAuth` por causa de um arquivo pela metade.
- **Login renovado pelo Claude Code com o app aberto:** a próxima leitura usa o token novo, sem precisar reabrir o AI Notch.
- **Relógio do computador errado:** a idade do dado e os horários de reinício usam o horário que o servidor informou para o reinício; se o horário de reinício já passou, a linha mostra "reiniciando" até a próxima leitura.
- **Percentual acima de 100 ou abaixo de 0 na resposta:** o anel fica entre 0% e 100%, e o texto mostra o valor informado (por exemplo, "104%").
- **Formato da resposta mudou (campo novo ou faltando):** campos desconhecidos são ignorados; se as janelas não puderem ser lidas, vale o estado `error` (com leitura anterior, `stale`), e o motivo técnico fica só no log, sem dados da conta.
- **Notch escondido:** o app continua lendo no mesmo intervalo, para mostrar o dado atual ao reaparecer.
- **Variável `CLAUDE_CONFIG_DIR` definida:** o app procura o login na pasta que ela indica, como o próprio Claude Code faz.
- **Várias contas do Claude:** fora de escopo; o app lê só o login padrão.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

**Leitura do login (credencial)**

- **FR-001**: O app DEVE ler o login do Claude Code no arquivo de credenciais do usuário (pasta padrão do Claude Code, ou a indicada por `CLAUDE_CONFIG_DIR`), apenas para leitura.
- **FR-002**: O app NUNCA PODE gravar, mover, renomear ou apagar o arquivo de credenciais, nem renovar o login com o token de renovação (constituição, princípio I).
- **FR-003**: Antes de enviar o token, o app DEVE confirmar que ele é um token de acesso do Claude (emissor esperado) e que não venceu; token vencido ou de outro emissor não é enviado e leva ao estado `needsAuth`.
- **FR-004**: O token só PODE ser enviado ao endereço oficial da Anthropic usado pelo `/usage` do Claude Code.

**Leitura do consumo**

- **FR-005**: O app DEVE buscar o consumo ao abrir e depois no máximo a cada 5 minutos, e nunca com intervalo menor que 5 minutos entre tentativas (constituição, princípio III).
- **FR-006**: Uma resposta 429 DEVE suspender novas tentativas até o fim do `Retry-After` (em segundos ou em data), e esse prazo DEVE ser respeitado mesmo depois de o app ser fechado e reaberto.
- **FR-007**: O formato da resposta do Claude DEVE ser interpretado num único lugar do código (constituição, restrições: endpoints internos).
- **FR-008**: O app DEVE guardar a última leitura bem-sucedida (percentuais, horários de reinício, momento da leitura e plano), sem token nem e-mail, para mostrar o dado antigo como antigo depois de reabrir.

**Estados**

- **FR-009**: O provedor Claude DEVE estar sempre em exatamente um destes estados, com estas regras:

| Estado | Quando | Notch | Card |
|---|---|---|---|
| `ok` | última leitura bem-sucedida há até 15 min | anel com percentual e cor da faixa | janelas com reinício e "Lido há N min" |
| `stale` | última leitura com sucesso há mais de 15 min, ou falha com leitura anterior guardada | anel esmaecido com o último percentual | "Dado de N min atrás: não consegui atualizar" |
| `needsAuth` | login ausente de token válido, vencido, de outro emissor, ou resposta 401/403 | último percentual esmaecido + ícone de alerta ("—" depois do reinício da janela); sem leitura, ícone de alerta + "Login" | "Lido há X h. Abra o Claude Code para atualizar."; sem leitura, "Login do Claude expirado. Abra o Claude Code para entrar de novo." |
| `backoff` | 429 até o fim do `Retry-After` | último anel esmaecido, ou ícone de espera | "O Claude pediu para esperar. Nova tentativa às HH:MM." |
| `error` | falha de rede, tempo esgotado, 5xx ou resposta ilegível, sem leitura anterior | "Sem dados" | "Não consegui ler o consumo do Claude. Nova tentativa em 5 min." |
| `none` | Claude Code sem login neste computador, ou resposta sem nenhuma janela medida | "Claude não conectado" ou "Sem medição" | explicação do caso, sem tentar ler se não há login |

- **FR-010**: Dado ausente NUNCA PODE aparecer como 0% (princípio III).

**Anel e card**

- **FR-011**: O anel DEVE mostrar a janela de 5 horas ("sessão atual"); se ela não vier na resposta, a janela semanal; o percentual em texto aparece sempre junto do anel.
- **FR-012**: As faixas de cor do anel são normal (abaixo de 70%), atenção (de 70% a 89%) e crítico (90% ou mais). As cores e os limites das faixas DEVEM vir do tema (princípio VII), com esses valores no tema padrão, e o contraste de cada cor contra o fundo DEVE ser validado como na spec 002.
- **FR-013**: Passar o mouse sobre o notch DEVE abrir o card de detalhes, e tirar o mouse do notch e do card DEVE fechá-lo. A aparência do card (cores, fonte, cantos, sombra) DEVE vir do tema.
- **FR-014**: O card DEVE mostrar uma linha por janela informada (5 horas, semanal e semanais por modelo, quando houver), cada uma com nome, percentual em texto, barra e reinício relativo e absoluto no horário local; e um rodapé com a idade da leitura, o plano (quando informado) e a mensagem do estado.
- **FR-015**: O card DEVE caber inteiro na área visível do monitor do notch.
- **FR-016**: Nenhum token, conteúdo do arquivo de credencial, e-mail ou identificador de conta PODE aparecer na interface, em mensagens de erro ou em logs.
- **FR-017**: A tela de Configurações DEVE mostrar o estado do Claude numa linha ("Claude: conectado, lido há 3 min", "Claude: login expirado" etc.), sem botões de ação nesta feature.

**Instalador**

- **FR-018**: Quando a instalação termina sem erro, o instalador DEVE avançar sozinho para a tela final; com erro, continua parando na tela de detalhes.

### Entidades Principais

- **Login do Claude (somente leitura)**: o que o app usa do arquivo do Claude Code: token de acesso, validade e plano. Nunca é guardado em outro lugar, mostrado ou registrado.
- **Leitura de consumo**: janelas de limite (nome, percentual, horário de reinício), plano, momento da leitura. A última leitura bem-sucedida é guardada na pasta de dados do app.
- **Estado do provedor**: um dos seis estados (`ok`, `stale`, `needsAuth`, `backoff`, `error`, `none`), com o motivo e, em `backoff`, o prazo para tentar de novo (guardado entre reinícios).
- **Tema (ampliado)**: ganha as cores e os limites das faixas do anel e a aparência do card.

## Critérios de Sucesso *(obrigatório)*

### Resultados Mensuráveis

- **SC-001**: Com o Claude Code logado, o percentual do anel bate com o "Sessão atual" do `/usage` do Claude Code (diferença de até 1 ponto) em 5 conferências feitas pelo Rodrigo em momentos diferentes.
- **SC-002**: Cada um dos 6 estados e cada resposta de erro da constituição (401, 403, 429 com `Retry-After`, falha de rede, token vencido, resposta sem nada medido) tem teste automatizado que passa, antes da integração com a conta real.
- **SC-003**: O card de detalhes abre em menos de 300 ms depois de o mouse parar sobre o notch.
- **SC-004**: Com o notch visível e parado, o app continua abaixo de 50 MB de memória e 1% de CPU (metas da spec 002), contando as leituras a cada 5 minutos.
- **SC-005**: Em 24 horas de uso com o app aberto, nenhuma leitura acontece com menos de 5 minutos de intervalo, conferido pelo log local de tentativas (só horário e resultado).
- **SC-006**: A `/security-review` não encontra token, e-mail ou conteúdo do arquivo de credencial em log, erro ou interface.

## Premissas

- O Claude Code (CLI) está instalado e logado no Windows do usuário, e é ele que mantém o login em dia (confirmado pelo Rodrigo em 26/12/2026).
- O endpoint interno de consumo continua respondendo no formato levantado na [pesquisa](pesquisa-provedor.md); se mudar, só o módulo do formato precisa de ajuste.
- A janela de 5 horas é a mais útil no dia a dia (é a primeira que o `/usage` do Claude Code mostra); o Rodrigo pode pedir outra na revisão.
- O notch continua sempre visível nesta feature; o modo escondido que aparece com o mouse é da spec 004, e o card desta spec funciona nos dois modos.
- As mensagens ao usuário ficam em português do Brasil.

## Fora de Escopo

- Codex, Copilot, Grok e outros provedores (uma spec para cada).
- Várias contas do Claude (pastas `~/.claude-<nome>`).
- Renovar o login sozinho (rodando o CLI escondido) e botão "Entrar" no card.
- Leitura pelo cache do Claude Desktop.
- Créditos extras (`extra_usage`) no card.
- Atividade em tempo real (anel girando enquanto o Claude trabalha), histórico e gráficos.
- Atualizar agora (botão de forçar leitura), que esbarraria no intervalo mínimo de 5 minutos.
- O modo escondido com hover, qualquer borda e a escolha de tema por tela (spec 004).
