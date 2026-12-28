# Especificação da Feature: Nova tela de Configurações

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-28

**Status**: Rascunho

**Entrada**: descrição do usuário: "Quero que o menu de configuração se torne um quadrado onde, na lateral esquerda teremos as opções Geral, Aparência, Provedores e Sobre. Cada um destes menus deve ter um ícone de identificação e depois o texto na frente. Do lado direito ficarão as opções para os usuários alterarem. Abaixo teremos um botão de Cancelar, Salvar."

## Contexto

Hoje a tela de Configurações é uma coluna estreita (420×520) com todas as opções empilhadas, e cada mudança vale e é salva na hora. Com as specs 004 a 007 a lista cresceu, e fica difícil achar as opções. O Rodrigo pediu uma tela quadrada com menu lateral e botões Cancelar e Salvar. Faz parte da versão 0.10.0, junto com o efeito Dissolver e as formas novas.

**Decidido com o Rodrigo (28/12/2026)**:
- O notch mostra a prévia ao vivo de cada mudança; **Cancelar** desfaz tudo o que mudou desde que a tela abriu; fechar pelo X vale como Cancelar.
- Divisão: **Geral** (mostrar o notch, iniciar com o Windows, atalho); **Aparência** (forma, modo, efeito, opacidade, tamanho); **Provedores** (estado do Claude e do Codex); **Sobre** (versão, atualizar, busca automática, links da privacidade e da política de assinatura).
- Tamanho fixo de cerca de 720×520, sem redimensionar.
- Ícones de linha de um conjunto aberto (Lucide, licença ISC).

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Achar as opções por seção (Prioridade: P1)

O usuário abre as Configurações e vê, à esquerda, Geral, Aparência, Provedores e Sobre, cada um com ícone e nome. Ao escolher uma seção, as opções dela aparecem à direita.

**Por que esta prioridade**: é o centro do pedido e organiza tudo o que já existe.

**Teste independente**: abrir a tela, passar pelas quatro seções e conferir que cada opção atual está na seção combinada, sem nenhuma perdida.

**Cenários de aceitação**:

1. **Dado** a tela aberta, **Quando** ela aparece, **Então** a seção Geral está selecionada e as opções dela estão à direita.
2. **Dado** a tela aberta, **Quando** o usuário escolhe Aparência, **Então** aparecem forma, modo, efeito, opacidade e tamanho, e a seção fica marcada no menu.
3. **Dado** o foco no menu, **Quando** o usuário usa as setas para cima e para baixo, **Então** a seleção passa de uma seção para outra; Tab leva às opções da seção.
4. **Dado** um leitor de tela, **Quando** o foco chega ao menu, **Então** ele anuncia o nome da seção e qual está selecionada; os ícones não são lidos.
5. **Dado** a tela, **Quando** ela abre, **Então** tem tamanho fixo de cerca de 720×520 e não pode ser redimensionada.

---

### História de Usuário 2 - Cancelar e Salvar (Prioridade: P1)

O usuário muda o que quiser, vê o resultado no notch na hora e decide no fim: Salvar mantém, Cancelar volta tudo como estava quando a tela abriu.

**Por que esta prioridade**: é a outra metade do pedido e muda o comportamento de hoje, em que tudo vale na hora sem volta.

**Teste independente**: mudar forma, efeito, opacidade e tamanho, clicar em Cancelar e conferir que o notch volta ao que era; repetir e clicar em Salvar, fechar e abrir de novo, e conferir que ficou.

**Cenários de aceitação**:

1. **Dado** uma mudança qualquer, **Quando** o usuário a faz, **Então** o notch mostra o resultado na hora (prévia).
2. **Dado** mudanças feitas, **Quando** o usuário clica em Cancelar, **Então** todas voltam ao valor de quando a tela abriu e a tela fecha.
3. **Dado** mudanças feitas, **Quando** o usuário fecha pelo X, **Então** acontece o mesmo que em Cancelar.
4. **Dado** mudanças feitas, **Quando** o usuário clica em Salvar, **Então** elas ficam, a tela fecha, e continuam valendo depois de reiniciar o app.
5. **Dado** a tela recém-aberta, **Quando** nada mudou, **Então** Salvar fica desabilitado.
6. **Dado** o clique em "Atualizar para…" na seção Sobre, **Quando** a atualização começa, **Então** ela não é desfeita por Cancelar (é uma ação, não uma preferência).

### Casos de Borda

- Algo muda por fora com a tela aberta (atualização encontrada, estado de um provedor, notch fechado pela bandeja): a tela mostra o valor novo, e Cancelar não desfaz o que o usuário não mudou nela.
- Falha ao desfazer uma das mudanças: a tela não fecha, mostra o aviso de erro e deixa tentar de novo.
- Atalho em edição quando o usuário clica em Cancelar: o atalho volta ao de antes (ou a nenhum).
- "Iniciar com o Windows" ou "Mostrar o notch" mudados fora da tela com ela aberta, sem o usuário ter mexido neles na tela: o valor de fora vira a referência, e Cancelar não o desfaz.
- O sistema recusa voltar uma preferência (atalho já usado por outro app): conta como falha ao desfazer.
- O app é fechado com a tela aberta: as mudanças feitas ficam (já estavam aplicadas); Cancelar só vale enquanto a tela está aberta.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: A tela DEVE ter tamanho fixo de cerca de 720×520, sem redimensionar.
- **FR-002**: O menu lateral DEVE ter Geral, Aparência, Provedores e Sobre, nessa ordem, cada um com ícone (decorativo) e nome.
- **FR-003**: Cada opção atual DEVE ficar numa única seção, conforme a divisão decidida; nenhuma opção some.
- **FR-004**: O menu DEVE funcionar pelo teclado (setas e Tab) e ser anunciado pelo leitor de tela com a seção selecionada.
- **FR-005**: Cada mudança DEVE valer na hora no notch (prévia), como hoje.
- **FR-006**: Cancelar e o X DEVEM devolver todas as preferências mudadas na tela ao valor de quando ela abriu, e então fechar.
- **FR-007**: Salvar DEVE fechar a tela mantendo as mudanças; fica desabilitado enquanto nada mudou.
- **FR-008**: Mudanças que não vieram da tela não DEVEM ser desfeitas por Cancelar. Exceção desejada: o tamanho feito arrastando a borda do notch com a tela aberta é desfeito, porque é uma prévia de "Tamanho".
- **FR-009**: Se desfazer falhar, a tela DEVE continuar aberta com o aviso de erro.
- **FR-010**: A seção Sobre DEVE ter os links para a política de privacidade e para a política de assinatura, abertos no navegador padrão.
- **FR-011**: A tela DEVE seguir o tema claro ou escuro do Windows, com contraste de pelo menos 4,5:1 no texto.

### Entidades Principais

- **Retrato de abertura**: os valores das preferências editáveis quando a tela abriu (visível, tamanho, início com o Windows, atalho, forma, modo, efeito, opacidade, busca de atualizações). É a referência de Cancelar.

## Critérios de Sucesso *(obrigatório)*

### Resultados Mensuráveis

- **SC-001**: Qualquer opção é encontrada em no máximo 2 cliques a partir da tela aberta.
- **SC-002**: Depois de mudar as 9 preferências editáveis e cancelar, 100% delas voltam ao valor de abertura.
- **SC-003**: Toda a tela é usável só com o teclado.
- **SC-004**: A tela abre em menos de 1 segundo, como hoje.

## Premissas

- A prévia ao vivo usa os mesmos caminhos de hoje, que já salvam a preferência; Salvar só fecha, e Cancelar regrava os valores de abertura. Assim nada muda no núcleo do app.
- Se o app cair com a tela aberta, as mudanças feitas ficam valendo.
- Os ícones vêm do Lucide (ISC); a licença acompanha o pacote.

## Fora de Escopo

- Mudar o que cada opção faz.
- Personalizar o card de detalhes (P11) e escolher tema pela tela.
- Busca de opções.
