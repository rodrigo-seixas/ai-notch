# Especificação da Feature: Formas novas, até 3 IAs e ícones oficiais

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-28

**Status**: Rascunho

**Entrada**: descrição do usuário: "Os ícones do menu lateral esquerdo devem ter cor e uma aparência um pouco mais 3D. As formas que temos devem permitir até 3 provedores diferentes, inclusive a gota. Os ícones dos provedores devem ser os ícones reais do sistema e não mais os que temos hoje. Coloque estas melhorias junto com as da spec 010." (Rodrigo, 28/12/2026)

## Contexto

Última parte da versão 0.10.0, depois da tela de Configurações (spec 008) e do Dissolver (spec 009). Fecha o P08 de [docs/personalizacao.md](../../docs/personalizacao.md) com as três formas que faltam e traz três ajustes pedidos no teste da 0.10.0.

**Decidido com o Rodrigo (28/12/2026)**:
- **Furo na tela**: um círculo por IA, lado a lado.
- **Dividido**: uma pílula separada por IA, com um espaço entre elas.
- **Líquido**: bolhas que se juntam ao aparecer e se separam ao sumir; paradas, ficam estáticas. O Rodrigo valida memória e CPU.
- Pílula expandida não entra (removida dos requisitos).
- Todas as formas, inclusive a Gota, mostram até 3 IAs.
- Os provedores aparecem com o ícone oficial, não mais com os símbolos genéricos.
- Os ícones do menu das Configurações ganham cor e relevo.

**Proposta (o Rodrigo valida no teste)**:
- O ícone oficial fica no centro do anel sempre, mesmo com uma IA só (antes, o símbolo só aparecia com duas).
- No Furo, o percentual fica dentro do anel, no centro do círculo, e o ícone da IA fica num selo pequeno na borda do círculo.
- Com 4 IAs ou mais (só quando Copilot e Grok existirem), a Gota, o Furo, o Dividido e o Líquido mostram as 2 de maior uso e "+N"; a Pílula também. O Cartão já mostra até 4 linhas.
- Ícones do menu: um quadrado arredondado colorido com degradê e sombra leve, com o desenho branco por cima (um por seção: Geral cinza-azulado, Aparência roxo, Provedores verde, Sobre azul).

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Formas que faltam (Prioridade: P1)

O usuário escolhe Furo na tela, Dividido ou Líquido em Aparência, e o notch passa a ter a forma escolhida, com cada IA no seu círculo, na sua pílula ou na sua bolha.

**Teste independente**: escolher cada forma nova com 1 e 2 IAs, conferir o desenho, o card de cada IA, o arrastar e o clique que passa fora da forma.

**Cenários de aceitação**:

1. **Dado** a seção Aparência, **Quando** o usuário olha "Forma", **Então** vê Pílula, Cartão, Gota, Furo na tela, Dividido e Líquido.
2. **Dado** o Furo escolhido, **Quando** há 2 IAs, **Então** aparecem 2 círculos lado a lado, cada um com o anel, o percentual e o ícone da IA.
3. **Dado** o Dividido escolhido, **Quando** há 2 IAs, **Então** aparecem 2 pílulas separadas por um espaço, cada uma com o anel e o percentual da sua IA.
4. **Dado** o Líquido escolhido, **Quando** o notch aparece (modo escondido ou ao abrir), **Então** as bolhas saem juntas do centro e se separam até o lugar, ligadas por pontes como líquido; ao sumir, voltam a se juntar.
5. **Dado** o Líquido parado, **Quando** nada muda, **Então** não há animação nem gasto de processamento.
6. **Dado** qualquer forma nova, **Quando** o mouse passa sobre uma IA, **Então** abre o card daquela IA.
7. **Dado** qualquer forma nova, **Quando** o usuário clica no espaço entre os círculos ou pílulas, **Então** o clique vai para o app que está atrás.
8. **Dado** qualquer forma nova, **Quando** o usuário arrasta ou muda o tamanho, **Então** funciona como na Pílula.

### História de Usuário 2 - Até 3 IAs em qualquer forma (Prioridade: P1)

Com 3 IAs conectadas, todas as formas mostram as 3, inclusive a Gota.

**Teste independente**: com dados de 3 IAs (o terceiro provedor ainda não existe no app; o teste usa dados sintéticos e imagens geradas para o Rodrigo conferir), conferir cada forma.

**Cenários de aceitação**:

1. **Dado** 3 IAs, **Quando** a forma é Pílula, Gota, Furo, Dividido ou Líquido, **Então** aparecem os 3 anéis, e a forma cresce para caber.
2. **Dado** 3 IAs no Cartão, **Quando** ele aparece, **Então** tem 3 linhas (já é assim).
3. **Dado** 4 IAs, **Quando** a forma não é o Cartão, **Então** aparecem as 2 de maior uso e "+2".

### História de Usuário 3 - Ícones oficiais das IAs (Prioridade: P2)

Cada anel mostra o ícone oficial da IA (o do Claude e o do Codex), colorido.

**Cenários de aceitação**:

1. **Dado** o notch com o Claude, **Quando** o anel aparece, **Então** tem o ícone oficial do Claude no centro, em qualquer forma.
2. **Dado** o card de uma IA, **Quando** ele abre, **Então** o título tem o ícone oficial ao lado do nome.
3. **Dado** o leitor de tela, **Quando** ele lê o anel, **Então** continua dizendo o nome da IA e o percentual (o ícone é decorativo).

### História de Usuário 4 - Ícones do menu com cor e relevo (Prioridade: P3)

Os quatro ícones do menu lateral das Configurações ganham cor e aparência de relevo.

**Cenários de aceitação**:

1. **Dado** a tela de Configurações, **Quando** ela abre, **Então** cada seção tem o ícone num quadrado colorido com relevo, no tema claro e no escuro.

## Casos de Borda

- IA sem leitura (sem login, aguardando, erro) numa forma com partes: o texto de estado não cabe; a parte mostra o ícone da IA e um sinal curto ("!" para login, "—" para o resto), e o texto inteiro vai para o leitor de tela.
- Nenhuma IA conectada: as formas novas mostram um único círculo, pílula ou bolha com o nome do app.
- Uma IA que entra ou sai com o notch à mostra (por exemplo, o Codex que conecta): a forma muda de tamanho; no Líquido, a bolha nova aparece se juntando às outras.
- Notch encostado na borda de baixo: as formas novas funcionam igual (só a Gota tem lado próprio).
- Reduzir movimento ligado: o Líquido aparece e some sem a animação das bolhas.
- Tema antigo sem as medidas das formas novas: valem as medidas padrão.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: A lista de formas DEVE ter Furo na tela, Dividido e Líquido, depois da Gota.
- **FR-002**: O Furo DEVE mostrar um círculo por IA, lado a lado, com o anel, o percentual escrito e o ícone da IA.
- **FR-003**: O Dividido DEVE mostrar uma pílula por IA, separadas por um espaço.
- **FR-004**: O Líquido DEVE mostrar uma bolha por IA, ligadas como líquido; ao aparecer, as bolhas se separam a partir do centro; ao sumir, se juntam.
- **FR-005**: Parado, o Líquido não DEVE animar nem ter laço de quadros.
- **FR-006**: Nas formas com partes separadas, o espaço entre as partes DEVE deixar o clique passar para o que está atrás.
- **FR-007**: Todas as formas DEVEM mostrar até 3 IAs; com 4 ou mais, as que não são o Cartão mostram as 2 de maior uso e "+N".
- **FR-008**: Cada anel DEVE ter o ícone oficial da IA; o nome continua no rótulo acessível.
- **FR-009**: Os ícones oficiais DEVEM vir de uma fonte com licença que permita o uso, com a atribuição registrada, e as marcas continuam dos seus donos.
- **FR-010**: Os ícones do menu das Configurações DEVEM ter cor e relevo, sem perder o contraste do texto ao lado.
- **FR-011**: As medidas das formas novas DEVEM vir do tema, com padrão para temas antigos.
- **FR-012**: A versão do app DEVE passar para 0.10.0.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: As 6 formas aparecem certas com 1, 2 e 3 IAs (conferido por teste e pelas imagens enviadas ao Rodrigo).
- **SC-002**: Com o Líquido parado, a CPU do app fica igual à da Pílula (conferido pelo Rodrigo no Gerenciador de Tarefas).
- **SC-003**: 100% dos cliques no espaço entre as partes vão para o app de trás.

## Premissas

- Os ícones oficiais vêm do pacote Lobe Icons (licença MIT), copiados só os desenhos usados (Claude e Codex, e já os do GitHub Copilot e do Grok, para quando esses provedores chegarem), sem o pacote inteiro. As marcas Claude e Codex são da Anthropic e da OpenAI; o uso é só para identificar o serviço, e o README diz isso.
- O terceiro provedor (Copilot ou Grok) ainda não existe: a capacidade para 3 é testada com dados sintéticos.

## Fora de Escopo

- Ícone escolhido pelo usuário (o resto do P07).
- Os provedores Copilot e Grok.
- Notch vertical nas laterais.
