# Especificação da Feature: Consumo do Copilot no notch

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2027-01-01

**Status**: Rascunho

**Entrada**: descrição do usuário: "Release rodando. Pode fazer o copilot agora sim." (Rodrigo, 01/01/2027). Insumo: [docs/pesquisa-provedor-copilot.md](../../docs/pesquisa-provedor-copilot.md).

## Contexto

O AI Notch mostra o Claude (spec 003), o Codex (spec 005) e o Grok (spec 012). O Copilot é o quarto provedor. O ícone oficial já está no app (spec 010), e a lista "No notch" (spec 016) já prevê o Copilot. Quem usa o Copilot só vê quanto da cota do mês gastou no github.com ou no ícone do Copilot do editor.

**Decidido**: ler a cota pelo próprio Copilot CLI (`copilot`), como o Codex e o Grok. O AI Notch não lê nem envia o token do Copilot nem o do `gh`; o CLI cuida do login.

## Esclarecimentos

### Sessão 2027-01-01

- P: Qual plano o Rodrigo tem? → R: Copilot Free.
- P: O Copilot CLI está instalado? → R: Sim, GitHub Copilot CLI 1.0.98, instalado pelo npm (`%APPDATA%\npm\copilot.cmd`).
- P: O CLI devolve a cota? → R: Sim. A sonda `scripts/copilot-quota-probe.ps1` rodou `copilot --headless --no-auto-update --stdio` e pediu `account.getQuota`. Veio `quotaSnapshots` com `chat` (200 no mês, 0 usados, 100% restante), `completions` (2.000, 0 usados) e `premium_interactions` com `hasQuota: false` (o Free não tem). O `resetDate` veio igual à hora da consulta: para o Free, o CLI não informa o reinício. Imagem em [sonda-free.png](./sonda-free.png); formato em [contracts/copilot-account-quota.md](./contracts/copilot-account-quota.md).
- P: No Free, qual cota vai no anel? → R (Rodrigo, 01/01/2027): chat no anel de dentro e sugestões de código no anel fino de fora, como a semana do Claude (spec 013).
- P: Com as 4 IAs ligadas, o notch mostra 2 anéis e "+2"? → R (Rodrigo, 01/01/2027, 19:53): não. O "+2" não faz nada ao clicar. Se o usuário quiser, as 4 aparecem ao mesmo tempo e o notch cresce para caber. O limite de IAs ainda será decidido por ele.
- P: O tamanho padrão do notch está bom? → R (Rodrigo, 01/01/2027, 19:53): não, está pequeno. O padrão fica 15% maior.

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Ver o consumo do mês do Copilot (Prioridade: P1)

Com o `copilot` instalado e o login feito, o notch mostra o anel do Copilot, com o ícone oficial e o percentual usado. O card mostra cada cota do mês e quando reinicia.

**Teste independente**: com uma resposta sintética de 30% do chat e 10% das sugestões, o notch mostra o anel do Copilot com 30% e o anel de fora com 10%, e o card lista as duas.

**Cenários de aceitação**:

1. **Dado** um plano pago com créditos premium (`premium_interactions.hasQuota`), **Quando** o notch aparece, **Então** o anel mostra o percentual usado dos créditos premium.
2. **Dado** o plano Free, **Quando** o notch aparece, **Então** o anel mostra o chat e o anel fino de fora mostra as sugestões de código.
3. **Dado** o mouse sobre o anel, **Quando** o card abre, **Então** mostra cada cota com cota (Chat, Sugestões de código, Créditos premium), o percentual e o reinício.
4. **Dado** um `resetDate` no passado ou até 1 minuto depois da hora da leitura, **Quando** o card abre, **Então** diz "reinicia no mês que vem", sem data inventada.
5. **Dado** as faixas do tema, **Quando** o Copilot passa de 75%, **Então** o anel usa a cor de atenção.
6. **Dado** o `copilot` não instalado, **Quando** o notch aparece, **Então** não há anel do Copilot.

### História de Usuário 2 - Entender quando o dado do Copilot não é confiável (Prioridade: P1)

**Cenários de aceitação**:

1. **Dado** uma leitura de mais de 15 minutos sem outra nova, **Então** o anel fica esmaecido (`stale`).
2. **Dado** o `copilot` sem login ("Not authenticated"), **Então** o Copilot aparece como "!" e some depois do tempo do tema (spec 011), e o card diz para rodar `copilot` e entrar com `/login`.
3. **Dado** um erro de limite, **Então** o Copilot espera e tenta depois (`backoff`).
4. **Dado** o `copilot` que não responde em 20 s, **Então** o processo é encerrado e o estado é `error`.
5. **Dado** uma cota ilimitada (`isUnlimitedEntitlement`) ou nenhuma cota com `hasQuota`, **Então** o estado é "sem medição" (`none`), nunca 0%.
6. **Dado** um `copilot` antigo, sem `account.getQuota` (erro -32601), **Então** o estado é `error` com o motivo no log, sem travar os outros provedores.

### História de Usuário 3 - Copilot nas Configurações (Prioridade: P2)

1. **Dado** a seção Provedores, **Então** o Copilot aparece com ícone, nome, última leitura e estado, e pode ser ligado, desligado e ordenado no notch (spec 016).

## Casos de Borda

- `copilot.ps1` do npm: o Windows não abre script como programa; o app usa o `copilot.cmd` ou o `copilot.exe`.
- O CLI procura atualização ao iniciar: o app passa `--no-auto-update` para não travar a leitura.
- Quatro IAs conectadas: as formas mostram as de maior uso e "+N" (spec 010).
- Plano anual antigo (premium requests): mesmo campo `premium_interactions`, mesma regra.
- Licença paga pela empresa: o CLI devolve a cota do usuário; orçamento do administrador fica fora.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: O app DEVE ler a cota do Copilot perguntando ao `copilot` instalado (`--headless --no-auto-update --stdio`, método `account.getQuota`), sem ler nem enviar token.
- **FR-002**: O processo DEVE rodar escondido, sem sessão nem pedido ao modelo, e ser encerrado em 20 s.
- **FR-003**: O anel DEVE mostrar os créditos premium quando houver; senão, o chat, com as sugestões de código no anel de fora.
- **FR-004**: O card DEVE listar cada cota com `hasQuota`, com o reinício; sem reinício válido, "reinicia no mês que vem".
- **FR-005**: Os seis estados (`ok`, `stale`, `needsAuth`, `backoff`, `error`, `none`) DEVEM valer para o Copilot, com as regras dos outros provedores.
- **FR-006**: Cota ilimitada ou sem cota DEVE virar "sem medição", nunca 0%.
- **FR-007**: O Copilot DEVE ter estado e log próprios, sem dado da conta.
- **FR-008**: A leitura do Copilot NÃO DEVE atrasar a dos outros provedores.
- **FR-009**: O Copilot DEVE entrar na lista do notch (spec 016), ligado e no fim da lista, como toda IA nova; como o Codex e o Grok, só aparece no notch quando tem algo a mostrar. Também aparece na seção Provedores.
- **FR-010**: A versão do app DEVE passar para 0.17.0.
- **FR-011**: Com até 4 IAs no notch, todas as formas DEVEM mostrar uma parte ou um anel para cada IA, sem "+N"; a Pílula, a Gota e as formas com partes crescem para caber (cada IA a mais cresce o que a terceira cresceu). O "+N" só volta com 5 IAs ou mais, com as 3 de maior uso.
- **FR-012**: O tamanho padrão do notch DEVE ser 15% maior (escala 1,15, mostrada como 115% nas Configurações). Quem já usa o app também ganha os 15%, uma vez, na migração das preferências (versão 3). Os botões de tamanho seguem de 10 em 10 pontos a partir de 115%.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: No Windows do Rodrigo (Free), o anel do Copilot bate com o ícone do Copilot no editor ou no github.com (validação do Rodrigo).
- **SC-002**: Cada um dos seis estados tem um teste com uma resposta sintética.
- **SC-003**: Uma leitura do Copilot termina em até 20 s, e os outros provedores continuam atualizando enquanto isso.

## Premissas

- O método `account.getQuota` é do SDK oficial do Copilot; a sonda confirmou o formato com o Free. As respostas de erro além de "Not authenticated" ainda são hipótese.

## Fora de Escopo

- A API de cobrança com token colado pelo usuário e o endpoint interno do VS Code.
- Gasto extra em US$, orçamento do administrador e detalhe por modelo.
