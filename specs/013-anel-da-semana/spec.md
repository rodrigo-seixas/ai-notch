# Especificação da Feature: Anel da semana em volta do anel da sessão

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-29

**Status**: Validada pelo Rodrigo no Windows em 29/12/2026

**Entrada**: descrição do usuário: "vamos ter um círculo para a sessão atual e outro para a sessão semanal. Praticamente a mesma coisa que foi implementada no codenotch" (Rodrigo, 29/12/2026, 10:31) e "O certo seria ter uma segunda linha mais fina ao redor dessa central. Esta linha tem que poder ser contínua ou pontilhada" (Rodrigo, 29/12/2026, 16:01). Junto: "Sobre a proposta do desvio do Codex, ok. Pode fazer."

## Contexto

O anel de cada IA mostra uma janela só. No Claude é a sessão de 5 h, e o consumo da semana fica escondido no card. Com 1% na sessão e 10% na semana, o anel parece vazio. O CodeNotch é só referência de comportamento.

## Esclarecimentos

### Sessão 2026-12-29

- P: Como os dois consumos aparecem? → R: Um segundo anel, mais fino, em volta do anel da sessão (Rodrigo, com a imagem do notch).
- P: O anel de fora é contínuo ou pontilhado? → R: Os dois, à escolha do usuário (Rodrigo). Proposta do Claude: a escolha fica em Configurações → Aparência, com contínuo como padrão.
- P: Quais IAs ganham o anel de fora? → R (proposta do Claude): só as que têm sessão e semana. Hoje são o Claude e o Codex pago. O Grok e o Codex Free têm uma janela só e ficam com um anel.
- P: O Codex sem login some do notch? → R: Sim. O Rodrigo aprovou corrigir o desvio da spec 011: o Codex que nunca entrou mostra o "!" e some depois do tempo do tema, como as outras IAs.

### Ajustes da validação (Rodrigo, 29/12/2026, 16:56) → versão 0.13.1

- O ícone do provedor tem sempre a mesma proporção, com ou sem o anel da semana. O anel da semana fica por fora e o desenho cresce, em vez de o anel da sessão encolher.
- O ícone passa de cerca de 11–12 px para 13 px (tema padrão em 100%), crescendo com o tamanho do notch.
- A espessura do anel no tema padrão passa de 3,6 px para 3 px.

## Cenários de Usuário e Testes *(obrigatório)*

### História 1 - Ver a sessão e a semana no mesmo anel (P1)

**Teste independente**: com 1% na sessão e 10% na semana, o anel do Claude mostra um arco curto por dentro e um arco de 10% por fora, mais fino.

1. **Dado** o Claude com sessão e semana, **Quando** o notch aparece, **Então** o anel de dentro mostra a sessão e o de fora, mais fino, mostra a semana.
2. **Dado** a semana acima da faixa de atenção do tema, **Quando** o notch aparece, **Então** o anel de fora usa a cor da faixa dele, mesmo que a sessão esteja normal.
3. **Dado** o Grok ou o Codex Free, **Quando** o notch aparece, **Então** o anel continua um só, do tamanho de antes.
4. **Dado** um leitor de tela, **Quando** ele lê o anel, **Então** ouve os dois percentuais.
5. **Dado** a semana que reiniciou depois da leitura, **Quando** o notch aparece, **Então** o anel de fora fica só com o trilho, sem número velho.

### História 2 - Escolher contínuo ou pontilhado (P2)

1. **Dado** Configurações → Aparência, **Quando** escolho "Pontilhado", **Então** o anel de fora vira pontos na hora, e a escolha continua depois de reabrir o app.
2. **Dado** que mudei para pontilhado, **Quando** clico em Cancelar, **Então** volta para contínuo.

### História 3 - Codex sem login some (P2)

1. **Dado** o Codex instalado e nunca logado, **Quando** o app lê, **Então** aparece o "!" e ele some depois do tempo do tema (spec 011).
2. **Dado** o login do Codex vencido, **Quando** o app lê, **Então** o "!" fica até entrar de novo.

## Requisitos *(obrigatório)*

- **FR-001**: A IA com sessão e semana DEVE mostrar a semana num anel mais fino em volta do anel da sessão.
- **FR-002**: Cada anel DEVE ter a própria cor de faixa e o próprio percentual.
- **FR-003**: A IA com uma janela só DEVE continuar com um anel, sem mudança.
- **FR-004**: O traço do anel de fora DEVE poder ser contínuo ou pontilhado, escolhido em Aparência, valendo na hora e guardado nas preferências. O padrão é contínuo.
- **FR-005**: O rótulo para leitor de tela DEVE ter os dois percentuais.
- **FR-006**: Dado ausente ou janela reiniciada nunca vira arco (princípio III).
- **FR-007**: O Codex que responde "sem conta" DEVE ficar como "não conectado" ("!" que some), e não como login vencido.
- **FR-008**: A versão do app DEVE passar para 0.13.0.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: Com o Claude em 1% na sessão e 10% na semana, o Rodrigo vê os dois arcos no notch (validação no Windows).
- **SC-002**: A troca contínuo e pontilhado aparece no notch sem reabrir o app.
- **SC-003**: Cada requisito tem teste automático.

## Fora de Escopo

- O percentual da semana em texto ao lado do anel (ele aparece no card e no leitor de tela).
- Anel de fora no Cartão (forma com linhas, que já mostra barras).
- Novo campo no tema para o traço.
