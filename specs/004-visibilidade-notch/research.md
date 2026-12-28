# Pesquisa técnica: Notch escondido que aparece ao passar o mouse

## R1. Esconder com a região da janela

- **Decisão**: usar `SetWindowRgn` na janela do notch. No modo escondido, a região é só o retângulo do traço (com uma folga para o mouse, R3). Visível, a região é a janela inteira. A janela não muda de tamanho nem de lugar para esconder ou mostrar.
- **Por quê**: fora da região, a janela não existe para o Windows: o clique e o mouse vão para o app de baixo, e nada é desenhado (FR-003). Como nada se move, não há quadro com a pílula fora do lugar.
- **Alternativas rejeitadas**: (a) encolher a janela até o traço: na borda de baixo a janela teria de subir para crescer (o quadro fantasma da spec 003); (b) `WS_EX_TRANSPARENT` ou ignorar o mouse na janela inteira: aí o traço também deixaria de perceber o mouse; (c) ler a posição do cursor a cada poucos ms: proibido pelo FR-007.
- **A confirmar no Windows (gate, T008)**: a região corta também a entrada do WebView2 filho; a transparência continua certa dentro da região; não há quadro fantasma ao mostrar e esconder.
- **Plano B, se o gate falhar**: encolher a janela até o traço só na borda de cima (cresce para baixo, como o card) e deixar a borda de baixo para a 004b.

## R2. Card acima na borda de baixo (FR-012)

- **Decisão**: com o notch grudado na base, a janela fica com a altura máxima do card acima da pílula, e a região mostra só a pílula (ou o traço). Ao abrir o card, a região passa a incluir o card; a janela não se move.
- **Altura reservada**: a maior altura do card no tema padrão com 4 janelas (cerca de 260 px lógicos na escala 1), multiplicada pela escala. Se o card medido passar disso, a janela cresce como hoje (caso raro, registrado).
- **No topo**: a janela continua crescendo para baixo ao abrir o card, como na spec 003. Não há quadro fantasma nesse sentido.

## R3. Traço e área de hover

- **Decisão**: o traço desenhado tem a espessura e a cor do tema (padrão 3 px, `#000000B3`) e a largura da pílula. A região do traço tem 5 px de altura, para o mouse acertar com folga, encostada na borda da área de trabalho.
- **Por quê**: na borda da tela o cursor para sozinho, então 5 px bastam; e cliques a partir de 6 px da borda chegam ao app de baixo (SC-003).

## R4. Aparecer e sumir

- **Máquina** (`src/notch/reveal.ts`, pura, com relógio injetado): `hidden` → (mouse no traço) → `arming` → (150 ms parado) → `showing` → (efeito) → `shown` → (mouse fora do notch e do card) → `leaving` → (600 ms) → `hiding` → (efeito) → `hidden`. Voltar o mouse em `leaving` cancela. Card aberto segura em `shown`.
- **Ordem com a região**: ao mostrar, primeiro a região cresce (comando `set_revealed(true)`), depois a página anima a entrada. Ao esconder, primeiro a página anima a saída, depois a região encolhe. Assim o efeito nunca é cortado.
- **Toque e caneta**: `pointerdown` no traço mostra na hora; tocar fora esconde.

## R5. Efeitos e reduzir movimento

- **Fade**: `opacity` de 0 até a opacidade em repouso. **Deslizar**: `transform: translateY` a partir da borda (para cima no topo, para baixo na base), com a mesma opacidade. **Nenhum**: troca direta.
- **Duração**: do tema (padrão 180 ms), por variável CSS.
- **Reduzir movimento**: `@media (prefers-reduced-motion: reduce)` zera as transições. O WebView2 segue a opção do Windows "Efeitos de animação" (a confirmar no gate).

## R6. Memória

- No modo escondido a página não é suspensa (precisa perceber o mouse no traço). A memória fica igual à do modo sempre visível, que é a comparação do SC-005.
- A janela da borda de baixo fica mais alta (R2). A área fora da região não é desenhada pelo Windows, mas o WebView2 aloca a superfície da janela inteira: medir no gate se isso muda a memória.

## R7. Grudar na borda

- **Decisão**: no fim do arraste (`settle` da spec 002), se a pílula ficou a até 24 px (tema, em px lógicos) da borda de cima ou de baixo da área de trabalho do monitor, ou se o modo é escondido, a pílula encosta nessa borda (a mais próxima, no modo escondido). A borda vai para as preferências (`edge: top | bottom | free`).
- **Posição salva**: a mesma da spec 002 (fração no monitor), mais a borda. Ao reabrir, a borda vale sobre a fração vertical, para a pílula continuar encostada mesmo se a barra de tarefas mudou de tamanho.
- **Margem transparente**: encostada, a margem da janela do lado da borda fica fora da tela, como já acontece perto das bordas.

## R8. Opacidade em repouso

- **Decisão**: a opacidade do tema (`opacity`, que já existe) é o padrão; a escolha nas Configurações (30% a 100%, passos de 10%) vale sobre ele. Com o mouse sobre o notch ou o card aberto, 100%.
- **Aviso**: a conta de contraste do tema (`worst_contrast`, spec 002) é refeita com a opacidade escolhida; abaixo de 4,5:1 as Configurações mostram o aviso de tema com contraste baixo, com texto próprio.
