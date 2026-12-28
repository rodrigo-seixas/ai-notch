# Especificação da Feature: Notch escondido que aparece ao passar o mouse

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-28

**Status**: Rascunho para revisão do Rodrigo

**Entrada**: descrição do usuário: "Spec 004 do AI Notch, primeira fatia da personalização (escolha do Rodrigo em 28/12/2026, 'Visibilidade primeiro'): o notch pode ficar escondido, com um traço fino na borda, e aparece ao passar o mouse sobre o traço; o notch gruda na borda de cima ou de baixo da tela; efeitos de entrada e saída fade e deslizar; opacidade do notch em repouso. As bordas laterais com o notch na vertical, o atalho de teclado e os demais efeitos (zoom, desfoque, dissolução) ficam para a spec 004b."

## Contexto

Hoje o notch fica sempre visível, por cima de tudo, no lugar onde o Rodrigo o deixou. A única alternativa é escondê-lo de vez nas Configurações. O levantamento de personalização ([docs/personalizacao.md](../../docs/personalizacao.md)) pede um meio-termo, marcado como **obrigatório antes do lançamento** (P01): escondido, fica só um traço preto fino, quase imperceptível, na borda da tela; ao passar o mouse sobre ele, o notch completo aparece com as informações.

Esta é a primeira fatia da antiga spec 004 do plano. Entram P01 (escondido com hover), parte de P04 (efeitos fade e deslizar), P04a (opacidade em repouso) e a parte da pergunta em aberto 1 que trata de grudar o notch na borda, só no topo e na base. Ficam para a spec 004b as bordas laterais com o notch na vertical, o atalho de teclado (P03) e os efeitos zoom, desfoque e dissolução.

## Esclarecimentos

### Sessão 2026-12-28

- P: Qual fatia da personalização entra na spec 004? → R: visibilidade primeiro. Entram o modo escondido com traço e hover, o notch grudando no topo ou na base, os efeitos fade e deslizar e a opacidade em repouso. As laterais, o atalho e os demais efeitos ficam para a 004b (decisão do Rodrigo no card de 28/12).

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Deixar o notch escondido e chamá-lo com o mouse (Prioridade: P1)

O Rodrigo escolhe "Escondido, aparece ao passar o mouse" nas Configurações. O notch some e deixa só um traço fino na borda da tela onde estava. Quando o mouse para sobre o traço, o notch aparece inteiro, com os anéis. O card abre como hoje, ao parar sobre um anel. Quando o mouse sai do notch e do card, o notch volta a ser só o traço.

**Por que esta prioridade**: é o requisito P01, obrigatório para o lançamento, e o que mais muda o uso diário. O notch deixa de cobrir conteúdo de outros apps o tempo todo.

**Teste independente**: com o modo escondido ligado e o notch na borda de cima, parar o mouse sobre o traço mostra o notch; tirar o mouse esconde de novo; clicar fora do traço chega ao app de baixo.

**Cenários de Aceitação**:

1. **Dado** o modo escondido e o notch na borda de cima, **Quando** o notch está escondido, **Então** só aparece um traço fino na borda, da largura do notch, e o resto da área do notch deixa os cliques passarem para o app de baixo.
2. **Dado** o notch escondido, **Quando** o mouse para sobre o traço por um instante, **Então** o notch aparece inteiro, com o efeito escolhido, e mostra os mesmos anéis do modo sempre visível.
3. **Dado** o notch que apareceu pelo traço, **Quando** o mouse sai do notch e do card, **Então** o notch volta a ser o traço depois de um instante, e não some se o mouse voltar antes disso.
4. **Dado** o notch que apareceu pelo traço, **Quando** o mouse para sobre um anel, **Então** o card da IA abre como no modo sempre visível, e o notch não some enquanto o card estiver aberto.
5. **Dado** o mouse passando rápido pela borda (por exemplo, a caminho de uma aba do navegador), **Quando** ele não para sobre o traço, **Então** o notch não aparece.
6. **Dado** o modo escondido, **Quando** o app reabre ou é atualizado, **Então** o notch volta escondido, na mesma borda e posição.

---

### História de Usuário 2 - Grudar o notch na borda de cima ou de baixo (Prioridade: P1)

Ao arrastar o notch e soltá-lo perto da borda de cima ou de baixo da tela, ele encosta nessa borda, como um notch de verdade. A borda é a que o modo escondido usa para o traço.

**Por que esta prioridade**: o modo escondido precisa de uma borda para o traço. Sem grudar, o notch ficaria escondido no meio da tela, sem traço possível.

**Teste independente**: soltar o notch a menos de uma distância curta da borda de cima o encosta no topo; soltar no meio da tela deixa onde foi solto (modo sempre visível).

**Cenários de Aceitação**:

1. **Dado** o modo sempre visível, **Quando** o Rodrigo solta o notch perto da borda de cima ou de baixo, **Então** ele encosta nessa borda, na mesma posição horizontal.
2. **Dado** o modo sempre visível, **Quando** o Rodrigo solta o notch longe das bordas, **Então** ele fica onde foi solto, como hoje.
3. **Dado** o notch longe das bordas, **Quando** o Rodrigo liga o modo escondido, **Então** o notch vai para a borda de cima ou de baixo mais próxima, na mesma posição horizontal.
4. **Dado** o modo escondido, **Quando** o Rodrigo arrasta o notch (visível pelo hover), **Então** ao soltar ele gruda na borda de cima ou de baixo mais próxima, e o traço passa para essa borda.
5. **Dado** o notch na borda de baixo, **Quando** há barra de tarefas nessa borda, **Então** o notch e o traço ficam logo acima da barra de tarefas, nunca atrás dela.
6. **Dado** o notch na borda de baixo, **Quando** o card abre, **Então** o card abre acima do notch, sem quadro fantasma (a limitação conhecida da spec 003, research.md R11).

---

### História de Usuário 3 - Escolher o efeito e a opacidade (Prioridade: P2)

Nas Configurações, o Rodrigo escolhe como o notch aparece e some (sem efeito, fade ou deslizar a partir da borda) e a opacidade do notch em repouso.

**Por que esta prioridade**: completa a experiência do modo escondido, mas o modo funciona sem efeito e com opacidade total.

**Teste independente**: com cada efeito escolhido, o notch aparece e some com aquele efeito; com opacidade de 60%, o notch parado fica a 60% e volta a 100% com o mouse sobre ele.

**Cenários de Aceitação**:

1. **Dado** o efeito "Deslizar", **Quando** o notch aparece, **Então** ele entra a partir da borda onde está e sai para ela.
2. **Dado** o efeito "Fade", **Quando** o notch aparece, **Então** ele surge gradualmente, sem se mover.
3. **Dado** a opção do Windows de mostrar animações desligada, **Quando** o notch aparece ou some, **Então** não há animação, com qualquer efeito escolhido.
4. **Dado** uma opacidade em repouso abaixo de 100%, **Quando** o mouse não está sobre o notch, **Então** o notch fica com essa opacidade; **Quando** o mouse está sobre ele ou o card está aberto, **Então** fica a 100%.
5. **Dado** uma opacidade que, junto com o tema, deixa o percentual com contraste abaixo do mínimo, **Quando** o Rodrigo a escolhe, **Então** as Configurações avisam que o consumo pode ficar ilegível, como já fazem para temas.
6. **Dado** qualquer escolha desta história, **Quando** o app reabre ou é atualizado, **Então** a escolha continua valendo.

---

### Casos de Borda

- **Vários monitores**: o traço fica na borda do monitor onde o notch está. Se esse monitor for desconectado, o notch vai para a borda de cima do monitor principal, como na spec 002.
- **Borda compartilhada entre monitores**: com um monitor em cima do outro, a borda de baixo do monitor de cima encosta na de cima do outro. O notch gruda na borda do monitor onde ele foi solto.
- **Tela cheia**: o traço e o notch continuam por cima de apps em tela cheia, como hoje. Esconder em tela cheia fica para uma spec futura.
- **Toque e caneta**: sem mouse, tocar no traço mostra o notch. Como o app não percebe toques fora dele, o notch volta a ser traço sozinho 3 s depois do último toque nele, a não ser que o card esteja aberto (ajuste da revisão de QA, 28/12/2026).
- **Notch escondido pelo menu**: a opção de esconder o notch de vez continua existindo nas Configurações e esconde também o traço.
- **Card aberto e mouse saindo pela área transparente**: o card fecha e o notch volta a ser traço, como o card já faz hoje.
- **Arrastar a partir do traço**: o traço não é arrastável; para mover, o Rodrigo chama o notch pelo hover e arrasta o notch.
- **Leitura atualizada com o notch escondido**: os anéis são atualizados mesmo escondido, para mostrar o dado atual assim que o notch aparecer.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

**Modos de visibilidade**

- **FR-001**: As Configurações DEVEM oferecer dois modos de visibilidade: "Sempre visível" (como hoje) e "Escondido, aparece ao passar o mouse". O padrão é "Sempre visível".
- **FR-002**: No modo escondido, o notch escondido DEVE aparecer só como um traço na borda onde está, da largura do notch, com espessura e cor definidas pelo tema (padrão: fino e escuro, quase imperceptível).
- **FR-003**: Fora do traço, a área do notch escondido NUNCA PODE capturar cliques nem o mouse: eles chegam ao app de baixo.
- **FR-004**: O notch DEVE aparecer quando o mouse fica parado sobre o traço por um tempo curto definido pelo tema (padrão de 150 ms, o mesmo do card), e NÃO DEVE aparecer quando o mouse só passa pelo traço.
- **FR-005**: O notch que apareceu DEVE voltar a ser traço quando o mouse sai do notch e do card por um tempo definido pelo tema (padrão de 600 ms), e NÃO DEVE sumir enquanto o mouse estiver sobre ele ou o card estiver aberto.
- **FR-006**: No modo escondido, os anéis, o card e as Configurações DEVEM funcionar como no modo sempre visível.
- **FR-007**: Detectar o mouse sobre o traço NÃO PODE usar leitura contínua da posição do cursor: o app continua abaixo de 1% de CPU parado (princípio IV).

**Borda**

- **FR-008**: Ao soltar o notch a uma distância curta da borda de cima ou de baixo do monitor (padrão do tema: 24 px na escala do monitor), ele DEVE encostar nessa borda, mantendo a posição horizontal.
- **FR-009**: No modo sempre visível, soltar longe das bordas DEVE deixar o notch onde foi solto (comportamento da spec 002).
- **FR-010**: Ao ligar o modo escondido, e ao soltar o notch no modo escondido, ele DEVE ir para a borda de cima ou de baixo mais próxima do monitor onde está.
- **FR-011**: A borda de baixo DEVE ser a da área de trabalho, acima da barra de tarefas; a de cima também respeita uma barra de tarefas no topo.
- **FR-012**: Com o notch na borda de baixo, o card DEVE abrir acima dele sem quadro fantasma, isto é, sem a pílula aparecer fora do lugar em nenhum quadro.

**Efeitos e opacidade**

- **FR-013**: As Configurações DEVEM oferecer o efeito de entrada e saída: "Nenhum", "Fade" ou "Deslizar" (a partir da borda onde o notch está). O padrão vem do tema ("Fade" no tema padrão), e a duração também (padrão de 180 ms).
- **FR-014**: Com a opção do Windows de mostrar animações desligada, o notch DEVE aparecer e sumir sem animação.
- **FR-015**: As Configurações DEVEM oferecer a opacidade do notch em repouso, de 30% a 100%, em passos de 10%. O padrão vem do tema.
- **FR-016**: Com o mouse sobre o notch ou o card aberto, o notch DEVE ficar a 100% de opacidade.
- **FR-017**: Quando a opacidade escolhida, junto com as cores do tema, deixar o percentual com contraste abaixo de 4,5:1, as Configurações DEVEM avisar que o consumo pode ficar ilegível (princípios III, V e VII), sem impedir a escolha.

**Preferências**

- **FR-018**: O modo de visibilidade, a borda, o efeito e a opacidade DEVEM ser salvos e sobreviver a reinícios e atualizações (princípio VII).
- **FR-019**: Os valores padrão (espessura e cor do traço, tempos, distância para grudar, efeito, duração e opacidade) DEVEM vir do tema, pelo mesmo caminho dos outros valores visuais (princípio VII). A escolha do usuário nas Configurações vale sobre o padrão do tema.

### Entidades Principais

- **Preferências de visibilidade**: modo (sempre visível ou escondido), borda (topo, base ou solto), efeito, opacidade em repouso. Ficam junto das preferências da spec 002.
- **Seção de visibilidade do tema**: espessura e cor do traço, tempo para aparecer, tempo para sumir, distância para grudar, efeito e duração padrão, opacidade padrão.

## Critérios de Sucesso *(obrigatório)*

### Resultados Mensuráveis

- **SC-001**: Em 20 tentativas do Rodrigo de parar o mouse sobre o traço, o notch aparece nas 20, e fica totalmente visível em até 400 ms depois de o mouse parar.
- **SC-002**: Em 20 passagens rápidas do mouse pela borda (a caminho de abas ou menus), o notch não aparece em pelo menos 18.
- **SC-003**: Com o notch escondido, cliques a partir de 6 px da borda, na área onde o notch fica quando visível, chegam ao app de baixo em 100% dos testes.
- **SC-004**: Em 100% das reaberturas e atualizações testadas, o modo, a borda, o efeito e a opacidade voltam como foram deixados.
- **SC-005**: Com o notch escondido e parado, o app continua abaixo de 1% de CPU, e a memória não aumenta em relação ao modo sempre visível.
- **SC-006**: Com o notch na borda de baixo, abrir o card 10 vezes numa gravação de tela não mostra nenhum quadro com a pílula fora do lugar.

## Premissas

- O traço e o notch são a mesma janela, que encolhe para o traço quando o notch está escondido. A forma de fazer isso é decisão do plano.
- O tema padrão ganha uma seção de visibilidade com os valores padrão; temas antigos sem essa seção continuam válidos e usam os padrões.
- O notch continua em forma de pílula na horizontal. As bordas laterais e o notch na vertical são da spec 004b.
- A memória acima da meta com o card aberto (até 65 MB, medida em 27/12) é um problema anterior e terá spec própria; esta spec não pode piorar esse número.

## Fora de Escopo

- Bordas laterais e notch na vertical (spec 004b).
- Atalho de teclado para mostrar o notch, P03 (spec 004b).
- Efeitos zoom, desfoque e dissolução (spec 004b).
- Esconder o notch quando houver um app em tela cheia.
- Formas, ícones e fontes (specs seguintes do plano de personalização).
- Uma tela de aparência separada: as opções entram na tela de Configurações que já existe.
