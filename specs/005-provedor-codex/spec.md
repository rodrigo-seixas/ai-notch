# Especificação da Feature: Consumo do Codex no notch

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-27

**Status**: Rascunho para revisão do Rodrigo

**Entrada**: descrição do usuário: "Spec 005 do AI Notch: consumo do Codex no notch. Insumo: docs/pesquisa-provedor-codex.md. Decisão do Rodrigo (27/12/2026): ler pelo app-server oficial do Codex, com o Codex CLI instalado uma vez como pré-requisito; o AI Notch nunca lê o login do Codex; o próprio Codex renova o login. O Rodrigo usa o app de desktop do Codex (Microsoft Store, plano Free com janela mensal); app e CLI compartilham a mesma pasta de dados. Histórias: segundo anel do Codex com percentual e reinício no card; os seis estados (inclui CLI não instalado, sem login, processo que não responde em 20 s, resposta sem janelas, limite); as duas contas no mesmo card. Fora de escopo: créditos pagos, várias contas, endpoint interno, sessões locais."

## Contexto

A spec 003 colocou o Claude no notch. O Rodrigo também usa o Codex, pelo app de desktop, no plano Free, que tem um limite mensal. Hoje ele só vê quanto gastou abrindo o Codex.

A spec 003 mostrou o risco de ler o login de outra ferramenta: o token vence quando a ferramenta não é usada, e a leitura fica numa zona cinzenta dos termos. O Codex tem um caminho melhor. A OpenAI oferece uma interface oficial para apps de terceiros consultarem o Codex instalado (o "app-server"), e o próprio Codex cuida do login ([pesquisa](../../docs/pesquisa-provedor-codex.md)). Por decisão do Rodrigo, o AI Notch usa só esse caminho e pede, uma vez, a instalação do Codex CLI, que compartilha o login com o app de desktop.

Esta spec numera como 005 porque a 004 está reservada para a personalização (notch em qualquer borda e aparecer ao passar o mouse).

## Esclarecimentos

### Sessão 2026-12-27

- P: Como ler o consumo do Codex? → R: pelo app-server oficial do Codex, com o Codex CLI instalado uma vez. O AI Notch não lê o arquivo de login do Codex nem o Gerenciador de Credenciais, e não usa o endereço interno de consumo (decisão do Rodrigo no card de 27/12).
- P: O app de desktop serve sozinho? → R: Não. No Windows do Rodrigo, o app da Microsoft Store não expõe um `codex` que outro programa possa chamar (pesquisa, seção 5).

### Sessão 2026-12-28

- P: Um card com as duas IAs ou um card por IA? → R: um card por IA. Com o mouse sobre o anel do Claude, o card mostra só o Claude; sobre o anel do Codex, só o Codex (pedido do Rodrigo depois de testar a v0.4.0). Muda a história 3 e o FR-015.

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Ver o consumo do Codex num segundo anel (Prioridade: P1)

Com o Codex CLI instalado e o login do Codex feito, o notch mostra um segundo anel, ao lado do anel do Claude, com o percentual já usado da janela principal do Codex e o número escrito ao lado. Cada anel tem o ícone do seu provedor, para não confundir os dois.

**Por que esta prioridade**: é o valor central da feature e a razão de o notch mostrar mais de um assistente.

**Teste independente**: com uma resposta sintética de 51% na janela mensal, o notch mostra o anel do Codex com metade preenchida e o texto "51%", e o anel do Claude continua como estava.

**Cenários de Aceitação**:

1. **Dado** o Codex CLI instalado, o login feito e uma leitura com 51% na janela mensal, **Quando** o notch está visível, **Então** aparece um segundo anel com o ícone do Codex, 51% preenchido e o texto "51%".
2. **Dado** um plano pago, com janelas de 5 horas e semanal, **Quando** o notch é desenhado, **Então** o anel do Codex mostra a janela de 5 horas.
3. **Dado** as faixas de cor do tema (70% e 90%), **Quando** o Codex passa de 75%, **Então** o anel usa a cor de atenção, com as mesmas regras do anel do Claude.
4. **Dado** o app aberto, **Quando** o consumo do Codex muda, **Então** o anel se atualiza na próxima leitura, que acontece no máximo a cada 5 minutos.
5. **Dado** o Codex CLI não instalado, **Quando** o notch é desenhado, **Então** não aparece anel do Codex, e o notch fica como na spec 003.

---

### História de Usuário 2 - Entender quando o dado do Codex não é confiável (Prioridade: P1)

O anel e o card dizem claramente quando o dado está velho, quando o Codex pede para entrar de novo, quando o Codex CLI não está instalado e quando o Codex pediu para esperar, sem nunca mostrar 0% no lugar de "não sei".

**Por que esta prioridade**: a constituição (princípios II e III) e a lição da spec 003: um número errado é pior que nenhum.

**Teste independente**: cada estado tem uma resposta sintética (ou um Codex falso) que produz o texto e o ícone esperados.

**Cenários de Aceitação**:

1. **Dado** uma leitura feita há mais de 15 minutos e nenhuma nova desde então, **Quando** o notch é desenhado, **Então** o anel do Codex fica esmaecido e o card diz "Dado de X atrás: não consegui atualizar" (`stale`).
2. **Dado** o Codex sem login, **Quando** o app tenta ler, **Então** o anel mostra o último percentual esmaecido com um "!", ou só o "!" se não houver leitura, e o card diz "Lido há X. Entre no Codex para atualizar." (com leitura) ou "Entre no Codex para ver seu consumo aqui." (sem leitura) (`needsAuth`). O mesmo vale para login vencido ou revogado. Depois do reinício de uma janela, o número dela vira "—", como no Claude (spec 003, v0.3.1).
3. **Dado** o Codex informando que o limite de consultas foi atingido, **Quando** o app tenta ler, **Então** espera pelo menos 15 minutos (ou o prazo informado) antes de tentar de novo, e o card diz "O Codex pediu para esperar. Nova tentativa às HH:MM." (`backoff`).
4. **Dado** o Codex que não responde em 20 segundos, sai com erro ou responde algo ilegível, **Quando** o app tenta ler, **Então** o app encerra o Codex que abriu, mostra `error` (ou `stale`, com leitura anterior) e tenta de novo depois de 5 minutos.
5. **Dado** o Codex CLI não instalado, **Quando** o usuário abre o card ou as Configurações, **Então** vê "Codex: não instalado. Instale o Codex CLI para ver o consumo aqui." (`none`), sem anel no notch.
6. **Dado** uma resposta sem nenhuma janela de limite, **Quando** o app lê, **Então** o card diz "O Codex não informou nenhum limite para esta conta." (`none`), sem anel.

---

### História de Usuário 3 - Ver o card da IA que está sob o mouse (Prioridade: P2)

Ao passar o mouse sobre o anel do Claude, o card mostra só o Claude; sobre o anel do Codex, só o Codex. Cada card tem as próprias janelas, reinícios, idade do dado e estado. As Configurações mostram uma linha por provedor.

**Por que esta prioridade**: com dois anéis, o usuário precisa saber de qual assistente é cada número e quando cada um volta. Fica atrás das histórias 1 e 2 porque o anel sozinho já entrega a maior parte do valor.

**Teste independente**: com leituras sintéticas dos dois provedores, o mouse sobre cada anel abre o card daquele provedor, com o título e as janelas certas, e sem o outro provedor.

**Cenários de Aceitação**:

1. **Dado** leituras dos dois provedores, **Quando** o mouse para sobre o anel do Codex, **Então** o card mostra só o Codex, com título, janelas ("Mês" para a janela mensal, "Sessão atual (5 h)" e "Semana" nos planos pagos), reinício, idade e plano; sobre o anel do Claude, só o Claude.
2. **Dado** o card aberto, **Quando** o mouse passa de um anel para o outro, **Então** o card troca para o provedor do novo anel, sem fechar.
3. **Dado** o Codex sem anel no notch (não instalado ou sem leitura), **Quando** o card abre, **Então** ele mostra só o Claude; o estado do Codex fica nas Configurações.
4. **Dado** a tela de Configurações aberta, **Quando** os estados mudam, **Então** aparecem duas linhas, "Claude: ..." e "Codex: ...", atualizadas.

---

### Casos de Borda

- **O Codex abre uma janela ou pede alguma interação:** o app abre o Codex escondido, sem janela de terminal, e nunca envia pedido ao modelo nem comando de login.
- **Duas leituras ao mesmo tempo:** nunca há mais de um Codex aberto pelo AI Notch. Se uma leitura ainda estiver rodando, a próxima espera.
- **AI Notch fechado no meio de uma leitura:** o Codex aberto pelo app é encerrado junto.
- **Codex atualizado e o formato da resposta muda:** campos desconhecidos são ignorados. Se as janelas não puderem ser lidas, vale `error` (com leitura anterior, `stale`), e o motivo técnico fica só no log, sem dados da conta.
- **Codex instalado depois de o AI Notch abrir:** a próxima tentativa encontra o Codex, sem reabrir o app.
- **Percentual acima de 100 ou abaixo de 0:** o anel fica entre 0% e 100%, e o texto mostra o valor informado.
- **Pasta de dados do Codex diferente da padrão (variável `CODEX_HOME`):** o Codex aberto pelo app herda o ambiente do usuário e usa a mesma pasta.
- **Notch escondido:** o app continua lendo no mesmo intervalo.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

**Fonte do dado**

- **FR-001**: O app DEVE obter o consumo do Codex só pela interface oficial que o Codex oferece para apps de terceiros, com o Codex CLI instalado no computador.
- **FR-002**: O app NUNCA PODE ler, copiar, gravar ou enviar o arquivo de login do Codex, nem o login guardado no Gerenciador de Credenciais do Windows, nem usar o endereço interno de consumo do ChatGPT (constituição, princípio I).
- **FR-003**: O app DEVE se identificar ao Codex com o nome "AI Notch" e a própria versão.
- **FR-004**: O app NUNCA PODE enviar ao Codex pedido ao modelo, comando de login ou comando que altere arquivos, configurações ou conversas; só consulta de conta e de limites.
- **FR-005**: O Codex aberto pelo app DEVE rodar escondido, sem janela, e ser encerrado depois de cada leitura, ou depois de 20 segundos sem resposta.
- **FR-006**: Nunca PODE haver mais de um Codex aberto pelo AI Notch ao mesmo tempo, e o Codex aberto pelo app DEVE ser encerrado quando o AI Notch fecha.

**Frequência e falhas**

- **FR-007**: O app DEVE ler o consumo do Codex ao abrir e depois no máximo a cada 5 minutos, e nunca com intervalo menor que 5 minutos entre tentativas (princípio III), com o mesmo comportamento do Claude ao sair da suspensão.
- **FR-008**: Um aviso de limite do Codex DEVE suspender novas tentativas até o prazo informado, ou por 15 minutos sem prazo, e esse prazo DEVE ser respeitado depois de reabrir o app.
- **FR-009**: O formato da resposta do Codex DEVE ser interpretado num único lugar do código (constituição, restrições: endpoints internos).
- **FR-010**: O app DEVE guardar a última leitura bem-sucedida do Codex (percentuais, reinícios, momento da leitura e plano), sem e-mail nem identificador de conta, para mostrá-la como antiga depois de reabrir.

**Estados**

- **FR-011**: O provedor Codex DEVE estar sempre em exatamente um destes estados:

| Estado | Quando | Notch | Card e Configurações |
|---|---|---|---|
| `ok` | leitura com sucesso há até 15 min | anel com o percentual | janelas, reinício, "Lido há X" e plano |
| `stale` | última leitura com mais de 15 min, ou falha depois de uma leitura | anel esmaecido | "Dado de X atrás: não consegui atualizar" |
| `needsAuth` | o Codex informa que não há login | último percentual esmaecido com "!" ("—" depois do reinício); sem leitura, só "!" | "Lido há X. Entre no Codex para atualizar." ou, sem leitura, "Entre no Codex para ver seu consumo aqui." |
| `backoff` | o Codex pediu para esperar | último percentual esmaecido ou, sem leitura, "Codex aguardando" | "O Codex pediu para esperar. Nova tentativa às HH:MM." |
| `error` | Codex não respondeu, saiu com erro ou respondeu algo ilegível, sem leitura anterior | sem anel | "Não consegui ler o consumo do Codex. Nova tentativa em X min." |
| `none` | Codex CLI não instalado, ou nenhuma janela informada | sem anel | "Codex: não instalado. Instale o Codex CLI para ver o consumo aqui." ou "O Codex não informou nenhum limite para esta conta." |

- **FR-012**: Dado ausente NUNCA PODE aparecer como 0% (princípio III).

**Interface**

- **FR-013**: O anel do Codex DEVE mostrar a janela principal informada pelo Codex (5 horas nos planos pagos, mensal no Free), com o percentual em texto ao lado e o ícone do Codex, usando as mesmas faixas de cor e o mesmo tema do anel do Claude.
- **FR-014**: O notch DEVE mostrar os anéis na ordem Claude e Codex. O do Claude segue a spec 003 sem mudança; o do Codex fica escondido em `none` e em `error` sem leitura, sem mudar o do Claude.
- **FR-015**: O card DEVE mostrar só o provedor cujo anel está sob o mouse (o último sobre o qual o mouse passou, quando ele está no ícone ou entre os anéis), com título, janelas (nome, percentual, barra e reinício relativo e absoluto), idade da leitura, plano e mensagem do estado, e DEVE continuar cabendo na área visível do monitor.
- **FR-016**: A tela de Configurações DEVE mostrar uma linha de estado para o Codex, abaixo da do Claude.
- **FR-017**: Nenhum token, e-mail ou identificador de conta do Codex PODE aparecer na interface, em mensagens de erro ou em logs; o log de tentativas do Codex guarda só horário, resultado e código.

### Entidades Principais

- **Leitura do Codex**: janelas de limite (nome, duração, percentual, reinício), plano e momento da leitura. A última leitura bem-sucedida é guardada na pasta de dados do app.
- **Estado do provedor Codex**: um dos seis estados, com o motivo e, em `backoff`, o prazo (guardado entre reinícios). Mesma máquina de estados do Claude.
- **Disponibilidade do Codex**: se o Codex CLI foi encontrado no computador, verificada a cada tentativa.

## Critérios de Sucesso *(obrigatório)*

### Resultados Mensuráveis

- **SC-001**: Com o Codex CLI instalado e o login feito, o percentual do anel do Codex bate com o que o app do Codex mostra (diferença de até 1 ponto) em 5 conferências feitas pelo Rodrigo em momentos diferentes.
- **SC-002**: Cada um dos 6 estados e cada falha (Codex não instalado, sem login, sem resposta em 20 s, saída ilegível, aviso de limite, resposta sem janelas) tem teste automatizado com fixtures sintéticas que passa antes da integração com a conta real.
- **SC-003**: Em 3 dias de uso sem abrir o terminal, o anel do Codex fica com dado atual em pelo menos 95% do tempo em que o computador está ligado e com rede, conferido pelo log local de tentativas. Isso mede se o login se mantém sozinho.
- **SC-004**: Com o notch visível e parado, o AI Notch continua abaixo de 50 MB de memória e 1% de CPU (metas da spec 002), sem contar o Codex aberto por alguns segundos a cada 5 minutos, que é medido à parte e documentado.
- **SC-005**: Em 24 horas, nenhuma leitura do Codex acontece com menos de 5 minutos de intervalo, e nunca há dois Codex abertos pelo app ao mesmo tempo.
- **SC-006**: A `/security-review` não encontra token, e-mail ou identificador de conta em log, erro ou interface, nem leitura do arquivo de login do Codex.

## Premissas

- O Rodrigo instala o Codex CLI uma vez no Windows nativo (não no WSL), e ele usa a mesma pasta de dados e o mesmo login do app de desktop, como diz a documentação da OpenAI.
- A interface oficial do Codex continua oferecendo a consulta de limites sem pedido ao modelo e sem gastar cota. A forma exata da resposta é confirmada no plano, a partir do esquema que o próprio Codex instalado gera.
- O próprio Codex renova o login quando a consulta é feita. Isso é hipótese até a medição de SC-003.
- O ícone do Codex usado no notch é um símbolo genérico ou o nome por extenso, sem logotipo da OpenAI, até confirmar as regras de marca.
- O intervalo de 5 minutos e o recuo de 15 minutos seguem a mesma regra do Claude, porque não há limite publicado para a consulta.

## Fora de Escopo

- Créditos pagos e saldo do Codex.
- Várias contas do Codex.
- O endereço interno de consumo do ChatGPT e a leitura do arquivo de login do Codex.
- Ler sessões e conversas locais do Codex.
- Instalar o Codex CLI pelo AI Notch: a spec só orienta o usuário.
- Copilot e Grok (specs futuras).
