# Especificação da Feature: Formas do notch (primeira leva)

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-28

**Status**: Rascunho para revisão do Rodrigo

**Entrada**: descrição do usuário: "Spec 006 do AI Notch: formas do notch (P08 de docs/personalizacao.md). Decidido em 24/12/2026: a primeira leva é pílula (já existe), cartão expandido e gota (teardrop/waterdrop, cobre "bolha d'água"); as demais formas (pílula expandida, furo na tela, dividido, líquido) ficam para specs seguintes, todas antes do lançamento. A forma vem do tema (princípio VII) e o usuário escolhe nas Configurações. Cada forma acomoda de 1 a 4 IAs (hoje Claude e Codex) e o card de detalhes. Funciona no modo sempre visível e no escondido (traço na borda, topo ou base), com os efeitos existentes; a área clicável segue a forma (cliques fora passam para o que está atrás). Fora de escopo: notch vertical nas laterais (vem depois das formas), ícones e fontes (spec própria), forma desenhada pelo usuário."

## Contexto

Hoje o notch só tem uma forma, a pílula. As formas são o requisito P08 de [docs/personalizacao.md](../../docs/personalizacao.md) e fazem parte do diferencial do AI Notch em relação ao CodeNotch (princípio VII). O conjunto completo tem sete formas e precisa estar pronto antes do lançamento. Esta spec entrega a primeira leva, decidida em 24/12/2026: pílula, cartão expandido e gota.

Depois das formas vêm o notch na vertical, nas bordas laterais, porque ele muda a geometria de cada forma (decisão do Rodrigo em 28/12/2026), e os ícones e as fontes (P07, P09).

## Esclarecimentos

### Sessão 2026-12-28

- P: O Cartão mostra mais informação que a pílula? → R: sim. Uma linha por IA, com o anel, o percentual e a hora do reinício.
- P: Com mais de uma IA, a Gota se alarga ou mostra só a de maior consumo? → R: ela se alarga até 2 IAs. A partir de 3, mostra a de maior consumo, e as outras ficam no card.
- P: A Gota pode ficar solta, longe das bordas? → R: não. Solta, ela aparece como pílula e volta a ser gota quando encosta no topo ou na base.
- Ordem de entrega: o Cartão sai primeiro, num PR pequeno, para o Rodrigo testar a troca de forma antes da Gota.

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Escolher a forma do notch (Prioridade: P1)

O Rodrigo abre Configurações → Aparência, vê as formas disponíveis (Pílula, Cartão e Gota) e escolhe uma. O notch muda na hora, sem reiniciar o app, e a escolha continua depois de reabrir.

**Por que esta prioridade**: é a fundação. Sem a escolha e sem a forma vindo do tema, as outras histórias não têm onde aparecer.

**Teste independente**: com a pílula e o cartão implementados, trocar entre os dois nas Configurações e reabrir o app.

**Cenários de aceitação**:

1. **Dado** o notch em Pílula, **Quando** o Rodrigo escolhe Cartão, **Então** o notch vira cartão em menos de 1 segundo, no mesmo lugar e com as mesmas IAs.
2. **Dado** a forma Cartão escolhida, **Quando** o app é fechado e aberto de novo, **Então** o notch abre em Cartão.
3. **Dado** um tema que define a forma Gota e o notch encostado no topo, **Quando** o tema é carregado, **Então** a Gota é o padrão até o usuário escolher outra. Com o notch solto, ele aparece como pílula, e as Configurações avisam: "A gota aparece quando o notch encosta no topo ou na base."
4. **Dado** uma preferência com uma forma que não existe, **Quando** o app abre, **Então** vale a forma do tema, e as outras preferências continuam como estavam.
5. **Dado** um tema com uma forma que não existe, **Quando** o tema é carregado, **Então** ele é recusado com um aviso, como um tema com qualquer outro campo inválido.
6. **Dado** o notch encostado no topo ou na base, **Quando** a forma muda ou o número de IAs muda, **Então** a forma nova continua encostada na mesma borda e dentro da área útil da tela.

---

### História de Usuário 2 - Cartão expandido (Prioridade: P1)

O cartão é um retângulo com cantos pouco arredondados, mais alto que a pílula. Ele mostra mais informação que a pílula: uma linha por IA, com o anel, o percentual e a hora do reinício da janela que está mais perto do limite.

**Por que esta prioridade**: é a forma mais diferente da pílula e a que mais testa o layout com várias IAs.

**Teste independente**: escolher Cartão com 1, 2 e 4 IAs (as duas últimas com dados de teste) e conferir que nada fica cortado.

**Cenários de aceitação**:

1. **Dado** o Cartão com Claude e Codex, **Quando** o notch é desenhado, **Então** as duas IAs aparecem com o percentual inteiro e legível.
2. **Dado** o Cartão com 4 IAs, **Quando** o notch é desenhado, **Então** nenhuma fica cortada ou sobreposta, e o cartão cresce em vez de diminuir o texto.
3. **Dado** o Cartão com o Claude em 42% e reinício às 14:00, **Quando** o notch é desenhado, **Então** a linha do Claude mostra o anel, "42%" e "reinicia 14:00". Uma IA sem leitura mostra o estado dela (por exemplo, "Entre no Codex"), nunca 0%.
4. **Dado** o Cartão, **Quando** o mouse para sobre uma IA, **Então** o card de detalhes daquela IA abre, como na pílula.

---

### História de Usuário 3 - Gota (Prioridade: P2)

A gota é a forma dos celulares com "notch em gota": pendurada na borda da tela, com a ligação à borda em curva suave. Com 1 ou 2 IAs, ela se alarga para caber as duas. Com 3 ou mais, mostra só a IA de maior consumo, e as outras ficam no card.

**Por que esta prioridade**: é a forma com mais cara de "notch", mas é a mais difícil de desenhar e de acomodar várias IAs.

**Teste independente**: escolher Gota no topo e na base, com 1 e 2 IAs.

**Cenários de aceitação**:

1. **Dado** a Gota encostada no topo, **Quando** o notch é desenhado, **Então** a parte larga fica colada na borda de cima e a ponta arredondada aponta para baixo.
2. **Dado** a Gota encostada na base, **Quando** o notch é desenhado, **Então** o desenho é o mesmo, espelhado: colada na borda de baixo, apontando para cima.
3. **Dado** a Gota com o notch solto, longe das bordas, **Quando** o notch é desenhado, **Então** ele aparece como pílula, e volta a ser gota ao encostar no topo ou na base.
4. **Dado** a Gota com Claude e Codex, **Quando** o notch é desenhado, **Então** os dois anéis aparecem com o percentual legível.
5. **Dado** a Gota com 3 ou 4 IAs, **Quando** o notch é desenhado, **Então** aparece só a IA de maior consumo, com uma marca discreta de que há outras, e o card mostra todas.

---

### História de Usuário 4 - A forma vale em todo o app (Prioridade: P2)

Qualquer forma funciona como a pílula funciona hoje: no modo sempre visível e no escondido, com o traço na borda, com os efeitos (Fade, Deslizar, Zoom e Desfoque), com o arraste, com o redimensionamento e com o card de detalhes. Clicar fora do desenho passa o clique para o que está atrás.

**Por que esta prioridade**: sem isso, a forma nova vira um modo especial que quebra o resto.

**Teste independente**: o roteiro da spec 004 e da 004b repetido com Cartão e com Gota.

**Cenários de aceitação**:

1. **Dado** o modo escondido com qualquer forma, **Quando** o notch some, **Então** fica o mesmo traço na borda de hoje, e passar o mouse no traço mostra a forma escolhida.
2. **Dado** qualquer forma, **Quando** o usuário clica num canto transparente fora do desenho (por exemplo, ao lado da ponta da gota), **Então** o clique chega à janela que está atrás.
3. **Dado** qualquer forma com o card aberto, **Quando** o card aparece, **Então** ele fica encostado na forma, sem cobri-la e sem sair da tela.
4. **Dado** qualquer forma, **Quando** o usuário arrasta ou redimensiona o notch, **Então** a forma acompanha sem se deformar: proporção e cantos ficam como o tema define.
5. **Dado** qualquer forma, **Quando** um efeito anima a entrada ou a saída, **Então** a forma inteira anima junta, e com o notch visível o percentual fica nítido e no lugar.

---

### Casos de Borda

- Nenhuma IA disponível: a forma aparece com o aviso que a pílula mostra hoje, sem ficar vazia ou deformada.
- Escala do Windows em 100%, 125%, 150% e 200%: a forma fica com a borda nítida e o clique segue o desenho em todas.
- Tema com tamanho pequeno demais para a forma (por exemplo, uma gota ou uma linha do cartão menor que o anel): o tema é recusado com um aviso que cita o campo, como já acontece com medidas fora da faixa.
- Troca de forma com o card aberto: o card fecha e reabre no lugar certo na próxima passada do mouse.
- Troca de forma no modo escondido: o notch continua escondido, e o traço fica onde estava.
- Monitor com a barra de tarefas no topo: a forma encostada no topo fica abaixo da barra, como a pílula hoje.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: O tema DEVE poder definir a forma do notch entre `pill`, `card` e `drop`. Sem o campo, vale `pill`.
- **FR-002**: As Configurações DEVEM listar as formas disponíveis com nome em português (Pílula, Cartão e Gota), e a escolha DEVE ser salva e valer na hora.
- **FR-003**: A forma escolhida pelo usuário DEVE valer mais que a do tema. Uma forma desconhecida na preferência DEVE ser ignorada (vale a do tema), sem zerar as outras preferências. Uma forma desconhecida no tema DEVE recusar o tema, como qualquer campo inválido.
- **FR-003a**: Trocar a forma ou mudar o número de IAs DEVE manter o notch encostado na borda onde estava e dentro da área útil.
- **FR-003b**: O card de detalhes DEVE abrir com a largura mínima dele (200 px na escala 1) em qualquer forma, inclusive na Gota.
- **FR-004**: Cada forma DEVE acomodar de 1 a 4 IAs sem cortar nem sobrepor o percentual.
- **FR-005**: O cartão DEVE ter cantos pouco arredondados e altura maior que a da pílula, e DEVE mostrar uma linha por IA com o anel, o percentual e a hora do reinício.
- **FR-006**: A gota DEVE ficar com a parte larga colada na borda onde o notch está (topo ou base) e a ponta arredondada para dentro da tela. Solta, longe das bordas, ela DEVE aparecer como pílula.
- **FR-006a**: A gota DEVE mostrar até 2 IAs. Com 3 ou mais, DEVE mostrar só a de maior consumo, com uma marca de que há outras. Uma IA sem leitura não conta como maior consumo.
- **FR-007**: A área clicável DEVE seguir o desenho da forma. Cliques fora do desenho, dentro da janela do notch, DEVEM chegar ao que está atrás.
- **FR-008**: Todas as formas DEVEM funcionar nos modos sempre visível e escondido, com os quatro efeitos, com o arraste, com o redimensionamento e com o card de detalhes, como a pílula hoje.
- **FR-009**: As medidas de cada forma (tamanho, cantos e curvas) DEVEM vir do tema, com faixas validadas. O tema padrão continua em pílula.
- **FR-010**: Com o notch visível, a forma NÃO DEVE deixar o percentual desfocado, cortado ou fora do lugar (princípio III).

### Entidades Principais

- **Forma**: o desenho do notch. Tem um identificador (`pill`, `card`, `drop`), um nome para a tela e as medidas que vêm do tema.
- **Tema**: ganha a forma padrão e as medidas de cada forma.
- **Preferências**: ganham a forma escolhida pelo usuário.

## Critérios de Sucesso *(obrigatório)*

### Resultados Mensuráveis

- **SC-001**: O Rodrigo troca de forma nas Configurações e vê o notch mudar em menos de 1 segundo, sem reiniciar o app.
- **SC-002**: Com 1, 2 e 4 IAs, nas três formas, nenhum percentual fica cortado ou sobreposto (conferido por captura de tela em 100% e 150% de escala).
- **SC-003**: Em 10 cliques fora do desenho (cantos transparentes), os 10 chegam à janela de trás.
- **SC-004**: O roteiro da spec 004 e da 004b (modo escondido, efeitos, arraste e card) passa com o Cartão e com a Gota sem nenhum passo novo.
- **SC-005**: Parado por um minuto, com qualquer forma, a memória fica no patamar medido na v0.7.1 e a CPU abaixo de 1%.

## Premissas

- A pílula continua sendo a forma padrão do tema padrão; nada muda para quem não escolher outra.
- As formas desta leva funcionam no topo, na base e soltas. O notch vertical nas laterais fica para depois.
- Hoje só há duas IAs (Claude e Codex). O caso de 4 IAs é testado com dados de teste.
- O traço do modo escondido continua igual em todas as formas: ele é o mesmo sinal de "o notch está aqui".
- As medidas iniciais do cartão e da gota são propostas para o Rodrigo ajustar no teste, como foi com o traço.

## Fora de Escopo

- As outras formas: furo na tela, dividido e líquido. Elas vêm em specs seguintes, todas antes do lançamento. A pílula expandida saiu dos requisitos em 28/12/2026.
- O notch vertical nas bordas laterais.
- Ícones e fontes personalizados (P07, P09).
- Forma desenhada ou importada pelo usuário.
- Personalização do card de detalhes (P11).
