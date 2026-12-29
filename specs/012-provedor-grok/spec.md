# Especificação da Feature: Consumo do Grok no notch

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-29

**Status**: Implementada, aguardando a validação do Rodrigo no Windows

**Entrada**: descrição do usuário: "Implementar o próximo provedor como sendo o Grok. Podemos fazer este primeiro." (Rodrigo, 29/12/2026). Insumo: [docs/pesquisa-provedor-grok.md](../../docs/pesquisa-provedor-grok.md).

## Contexto

O AI Notch mostra o Claude (spec 003) e o Codex (spec 005). O Grok é o terceiro provedor. As formas já aceitam até 3 IAs, e o ícone oficial do Grok já está no app desde a spec 010. Quem usa o Grok, com assinatura SuperGrok, só vê quanto da cota semanal já gastou abrindo o grok.com ou o CLI.

**Proposta, para o Rodrigo confirmar na revisão**: ler a cota pelo próprio CLI da xAI (Grok Build, `grok`), como o Codex faz pelo app-server. O AI Notch não lê nem envia o token do Grok, e o CLI cuida do login. A alternativa, que ler o token de `auth.json` e chamar o endereço interno da xAI, fica fora de escopo (é a mesma zona cinzenta do Claude, spec 003).

## Esclarecimentos

### Sessão 2026-12-29

- P: O Rodrigo tem o Grok Build e uma assinatura com cota? → R: Sim. Ele instalou o Grok Build 1.0.122 no Windows pelo PowerShell e entrou com `grok login`. O `/usage` mostra "Weekly limit (SuperGrok)", 28%, "Resets: January 1, 17:42".
- P: `grok usage --json` serve? → R: Não. No Windows, o comando responde "can't show your plan's usage here yet". Fica só o caminho pela conexão interna do CLI (`grok agent stdio`).
- P: O `grok agent stdio` devolve a cota? → R: Sim. O Rodrigo rodou a sonda `scripts/grok-billing-probe.ps1` no Windows: `_x.ai/billing` devolveu `creditUsagePercent` 28.0, período `USAGE_PERIOD_TYPE_WEEKLY` terminando em 01/01/2027 às 20:42 UTC (17:42 em Brasília) e `subscription_tier` "SuperGrok". Bate com o `/usage`. O formato está em [contracts/grok-agent-stdio.md](./contracts/grok-agent-stdio.md).

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Ver o consumo semanal do Grok (Prioridade: P1)

Com o `grok` instalado e o login feito, o notch mostra um anel do Grok, com o ícone oficial e o percentual usado da cota semanal. O card mostra quando a cota reinicia.

**Teste independente**: com uma resposta sintética de 40% na semana, o notch mostra o anel do Grok com 40% e o card diz o dia do reinício.

**Cenários de aceitação**:

1. **Dado** o `grok` instalado, o login feito e 40% de uso, **Quando** o notch aparece, **Então** há um anel do Grok com 40%, ao lado do Claude e do Codex.
2. **Dado** o mouse sobre o anel do Grok, **Quando** o card abre, **Então** mostra "Semana", o percentual, o reinício e o plano (SuperGrok ou SuperGrok Heavy).
3. **Dado** as faixas do tema, **Quando** o Grok passa de 75%, **Então** o anel usa a cor de atenção, como os outros.
4. **Dado** o app aberto, **Quando** o consumo muda, **Então** o anel se atualiza na próxima leitura, no máximo a cada 5 minutos.
5. **Dado** o `grok` não instalado, **Quando** o notch aparece, **Então** não há anel do Grok.

### História de Usuário 2 - Entender quando o dado do Grok não é confiável (Prioridade: P1)

O anel, o card e a seção Provedores dizem quando o dado está velho, quando é preciso entrar de novo e quando o Grok pediu para esperar, sem nunca mostrar 0% no lugar de "não sei".

**Cenários de aceitação**:

1. **Dado** uma leitura de mais de 15 minutos sem outra nova, **Quando** o notch aparece, **Então** o anel fica esmaecido (`stale`).
2. **Dado** o `grok` sem login, **Quando** o app lê, **Então** o Grok aparece como "!" e some depois do tempo do tema (spec 011).
3. **Dado** o login vencido, **Quando** o app lê, **Então** o Grok mostra o aviso de login (`needsAuth`) e o card diz para rodar `grok login`.
4. **Dado** um erro de limite, **Quando** o app lê, **Então** o Grok espera e tenta depois (`backoff`).
5. **Dado** o `grok` que não responde em 20 s, **Quando** o tempo passa, **Então** o processo é encerrado e o estado é `error`.
6. **Dado** uma resposta sem percentual (plano Heavy sem número, conta de equipe), **Quando** o app lê, **Então** o estado é "sem medição" (`none`), nunca 0%.
7. **Dado** um `grok` antigo, sem o método de cota, **Quando** o app lê, **Então** o estado é `error` com o motivo no log, sem travar os outros provedores.

### História de Usuário 3 - Grok nas Configurações (Prioridade: P2)

A seção Provedores mostra o Grok com o ícone oficial, o nome, a última leitura e o estado, abaixo do Codex.

**Cenários de aceitação**:

1. **Dado** a seção Provedores, **Quando** ela abre, **Então** o Grok aparece depois do Claude e do Codex, no formato da spec 011.

## Casos de Borda

- Resposta no formato antigo (limite e uso em centavos): o percentual é `usado / limite`; limite zero vira "sem medição", não "esgotado".
- Cota reiniciada antes da data (a xAI já fez isso sem aviso): vale a leitura nova.
- `GROK_HOME` trocado pelo usuário: o CLI resolve sozinho; o AI Notch não lê a pasta.
- Três IAs conectadas: as formas já cabem 3 (spec 010). Com 4 ou mais, as 2 de maior uso e "+N".
- O Grok não tem janela de 5 h: com os dois anéis (spec futura), o Grok fica com um anel só.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: O app DEVE ler a cota do Grok perguntando ao `grok` instalado, sem ler nem enviar o token (proposta, a confirmar).
- **FR-002**: O processo DEVE rodar escondido, sem pedido ao modelo, e ser encerrado em 20 s.
- **FR-003**: O anel DEVE mostrar a cota semanal, com o reinício e o plano no card.
- **FR-004**: Os seis estados (`ok`, `stale`, `needsAuth`, `backoff`, `error`, `none`) DEVEM valer para o Grok, com as mesmas regras dos outros provedores.
- **FR-005**: Uma resposta sem percentual DEVE virar "sem medição", nunca 0%.
- **FR-006**: O Grok DEVE ter estado guardado e log de tentativas próprios, sem dado da conta (sem token, e-mail ou equipe).
- **FR-007**: A leitura do Grok NÃO DEVE atrasar a do Claude nem a do Codex.
- **FR-008**: O Grok DEVE aparecer na seção Provedores e no card como os outros.
- **FR-009**: A versão do app DEVE passar para 0.12.0.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: Com o `grok` instalado e o login feito, o anel do Grok bate com o `/usage` do CLI (validação do Rodrigo).
- **SC-002**: Cada um dos seis estados tem um teste com uma resposta sintética.
- **SC-003**: Uma leitura do Grok termina em até 20 s, e o Claude e o Codex continuam atualizando enquanto isso.

## Premissas

- O Rodrigo tem SuperGrok e o `grok` instalado (confirmado em 29/12/2026).
- O método de cota do CLI (`_x.ai/billing`) não é documentado pela xAI. A sonda no Windows do Rodrigo confirmou o formato da resposta com cota; as respostas de erro (sem login, limite) ainda são hipótese.

## Fora de Escopo

- Ler o token de `auth.json` e chamar o endereço interno da xAI.
- Créditos pré-pagos, cupons de reinício, a API paga (`api.x.ai`) e contas de equipe.
- Os dois anéis, sessão e semana (spec própria, depois desta).
- GitHub Copilot.
