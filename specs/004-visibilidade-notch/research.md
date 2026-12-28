# Pesquisa técnica: Notch escondido que aparece ao passar o mouse

## R1. Esconder com a região da janela

- **Decisão**: usar `SetWindowRgn` na janela do notch. No modo escondido, a região é só o retângulo do traço (com uma folga para o mouse, R3). Visível, a região é a janela inteira. A janela não muda de tamanho nem de lugar para esconder ou mostrar.
- **Por quê**: fora da região, a janela não existe para o Windows: o clique e o mouse vão para o app de baixo, e nada é desenhado (FR-003). Como nada se move, não há quadro com a pílula fora do lugar.
- **Alternativas rejeitadas**: (a) encolher a janela até o traço: na borda de baixo a janela teria de subir para crescer (o quadro fantasma da spec 003); (b) `WS_EX_TRANSPARENT` ou ignorar o mouse na janela inteira: aí o traço também deixaria de perceber o mouse; (c) ler a posição do cursor a cada poucos ms: proibido pelo FR-007.
- **A confirmar no Windows (gate, T014)**: a região corta também a entrada do WebView2 filho; a transparência continua certa dentro da região; não há quadro fantasma ao mostrar e esconder.
- **Resultado do gate (Rodrigo, 28/12/2026, v0.5.0)**: aprovado. O clique logo abaixo do traço chega ao app de baixo, o notch não pisca nem aparece fora do lugar, e as leituras dos dois provedores seguiram normais. Memória ficou em cerca de 70 MB por bastante tempo, sem baixar (acima dos 65 MB da v0.4.0; segue em acompanhamento, e a spec de memória continua pendente). O plano B não foi necessário.
- **Plano B, se o gate falhar**: encolher a janela até o traço só na borda de cima (cresce para baixo, como o card) e deixar a borda de baixo para a 004b.

- **Região sempre em dia (revisão de QA)**: a região é um retângulo fixo em px físicos e não acompanha `set_size`. Uma função única, `sync_region`, recalcula e aplica a região depois de todo `set_size` e `set_position` (`open_card`, `close_card`, `apply_scale`, `refit_to_monitor_scale`, `settle`, `apply_visibility`, `set_revealed`). Quando a região seria a janela inteira (notch revelado no topo, ou modo sempre visível no topo), ela é nula (`SetWindowRgn(hwnd, 0)`), que segue o tamanho da janela sozinha. Depois da chamada, a região é do sistema: não chamar `DeleteObject`.
- **Ao mostrar pelo menu** (`apply_visibility(true)` e segunda instância) no modo escondido, a região volta ao traço antes do `show()`.

- **Bug do teste da v0.5.1 (Rodrigo, 28/12/2026)**: com a região da pílula na base, o Windows passou a desenhar a moldura clássica (barra de título e botões) e ela não saía mais. Causa: o tao mantém os estilos de moldura (`WS_CAPTION`, `WS_THICKFRAME`) numa janela sem decoração e só os esconde; com uma região, o Windows volta a desenhá-los. Os mesmos estilos fazem o arraste do Windows puxar a janela para baixo quando ela passa do topo, o que, somado ao ajuste 300 ms depois, dava o "passo para cima". Correção: `window_region::apply` tira esses estilos a cada chamada (o tao os reaplica ao mostrar a janela), e o ajuste depois de soltar caiu para 100 ms.

**Correção na v0.6.0 (28/12/2026)**: no teste da história 3, a barra de título "AI Notch" voltou a aparecer no topo do traço e acima do card na base. Tirar os estilos a cada `apply` não bastava, porque o tao reaplica os estilos em outros momentos além do `show`. Agora a janela do notch tem um subclass (`SetWindowSubclass`) que recusa os bits de moldura em `WM_STYLECHANGING` e não pinta área de moldura (`WM_NCPAINT` e `WM_NCACTIVATE` sem redesenho). A validação é visual, no Windows (Cenários B e C).

## R2. Card acima na borda de baixo (FR-012)

- **Decisão**: com o notch grudado na base, a janela fica com a altura máxima do card acima da pílula, e a região mostra só a pílula (ou o traço). Ao abrir o card, a região passa a incluir o card; a janela não se move.
- **Altura reservada**: a maior altura do card no tema padrão com 4 janelas (cerca de 260 px lógicos na escala 1), multiplicada pela escala. Se o card medido passar disso, a janela cresce como hoje (caso raro, registrado).
- **No topo**: a janela continua crescendo para baixo ao abrir o card, como na spec 003. Não há quadro fantasma nesse sentido.
- **Âncora pela pílula, não pela janela (revisão de QA)**: com a reserva, o centro da janela deixa de ser o centro da pílula. O `Layout` ganha `reserve_above` (px lógicos, 0 fora da base), e todo o posicionamento passa a contar com o **retângulo da pílula**: `settle_after_move`, `decide_origin`, `clamp_origin`, `monitor_for_point` (pelo centro da pílula), `keep_center` no `apply_scale` e o `fx`/`fy` salvo. Assim o `fy` salvo é o mesmo nos dois modos, e a escolha do monitor numa borda compartilhada não erra.
- **Trocar de borda no arraste**: o arraste em si não muda o tamanho. No `settle`, se a borda passou de `bottom` para outra, a janela perde a reserva (encolhe e a origem desce o mesmo tanto); se passou para `bottom`, ganha a reserva (cresce e a origem sobe). A pílula não sai do lugar na tela.
- **Modo sempre visível na base**: a reserva também existe, e a região é a pílula com a margem (para a sombra não sair cortada); a área reservada não segura cliques.

## R3. Traço e área de hover

- **Decisão**: a região do traço tem **5 px físicos** de altura em qualquer escala, encostada na borda da área de trabalho, e a largura da pílula. O traço desenhado fica dentro dela: espessura `stripThickness × escala`, limitada a 5 px físicos; cor do tema (padrão 3 px lógicos, `#000000B3`).
- **Por quê**: na borda da tela o cursor para sozinho, então 5 px bastam; e cliques a partir de 6 px físicos da borda chegam ao app de baixo (SC-003) em qualquer escala.
- **Risco aceito**: na base (acima da barra de tarefas) e numa borda compartilhada entre monitores, o cursor não para na borda: sobram 5 px no meio da tela e acertar fica mais difícil. O gate mede isso na base também; se o SC-001 falhar ali, a região da base cresce para 8 px físicos, ainda abaixo do que a barra de tarefas ocupa.

## R4. Aparecer e sumir

- **Máquina** (`src/notch/reveal.ts`, pura, com relógio injetado): `hidden` → (mouse no traço) → `arming` → (150 ms **sem movimento**) → `showing` → (duração do efeito) → `shown` → (mouse fora do notch e do card) → `leaving` → (600 ms) → `hiding` → (duração do efeito) → `hidden`.
- **Arma só parado (revisão de QA)**: cada `pointermove` no traço recomeça a contagem de 150 ms. Deslizar pela borda a caminho das abas não arma (SC-002).
- **Voltas**: voltar o mouse em `leaving` cancela; voltar em `hiding` reverte para `showing` (a região ainda está aberta). Card aberto segura em `shown`.
- **O tempo é da máquina, não do CSS**: o fim de `showing` e de `hiding` vem de um temporizador da máquina com a duração resolvida (0 com o efeito "Nenhum", com `effectMs: 0` ou com reduzir movimento). Nada depende de `transitionend`, que não chega quando a transição vale 0.
- **Corrida com o comando**: em `hiding`, o `set_revealed(false)` só é chamado ao fim do tempo e só se a máquina ainda estiver em `hiding`; a resposta de um `set_revealed` antigo é ignorada se o estado já mudou (contador de geração). Quando a região cresce sob um cursor parado, a página não recebe `pointerenter` até o mouse se mexer, por isso o estado depois de `showing` é `shown` mesmo sem evento, e só um `pointerleave` leva a `leaving`.
- **Sem `setInterval`**: só `setTimeout` de um disparo, e nenhum comando novo lê o cursor (FR-007).
- **Ordem com a região**: ao mostrar, primeiro a região cresce (comando `set_revealed(true)`), depois a página anima a entrada. Ao esconder, primeiro a página anima a saída, depois a região encolhe. Assim o efeito nunca é cortado.
- **Toque e caneta**: `pointerdown` de toque ou caneta no traço mostra na hora (sem a espera de 150 ms). A janela não é focável e não percebe toques fora dela, então o notch volta a ser traço 3 s depois do último toque nele, a não ser com o card aberto.
- **Traço não arrasta**: com o notch em `hidden` ou `arming`, o `pointerdown` não marca o arraste (`startDragging`); arrastar só com o notch revelado.

## R5. Efeitos e reduzir movimento

- **Fade**: `opacity` de 0 até a opacidade em repouso. **Deslizar**: `transform: translateY` a partir da borda (para cima no topo, para baixo na base), com a mesma opacidade. **Nenhum**: troca direta.
- **Duração**: do tema (padrão 180 ms), por variável CSS.
- **Reduzir movimento**: `@media (prefers-reduced-motion: reduce)` zera as transições, e a página lê `matchMedia('(prefers-reduced-motion: reduce)')` para a máquina usar duração 0. O WebView2 segue a opção do Windows "Efeitos de animação" (a confirmar no gate).
- **Opacidade com o mouse**: a opacidade em repouso só vale com o notch parado; com o mouse em cima ou o card aberto, 100% (FR-016), **também no modo sempre visível**. Isso muda o comportamento atual (hoje `--notch-opacity` é fixo), de propósito.

## R6. Memória

- No modo escondido a página não é suspensa (precisa perceber o mouse no traço). A memória fica igual à do modo sempre visível, que é a comparação do SC-005. A suspensão continua só para o "Mostrar o notch" desligado, que esconde também o traço.
- A janela da borda de baixo fica mais alta (R2). A área fora da região não é desenhada pelo Windows, mas o WebView2 aloca a superfície da janela inteira: medir no gate e no Cenário B, nos dois modos, se isso muda a memória (premissa: não passar dos 65 MB medidos na v0.4.0).

## R7. Grudar na borda

- **Decisão**: no fim do arraste (`settle` da spec 002), se a pílula ficou a até 24 px (tema, em px lógicos) da borda de cima ou de baixo da área de trabalho do monitor, ou se o modo é escondido, a pílula encosta nessa borda (a mais próxima, no modo escondido). A borda vai para as preferências (`edge: top | bottom | free`).
- **Posição salva**: a mesma da spec 002 (fração no monitor, calculada pela pílula, R2), mais a borda. Ao reabrir, a borda vale sobre a fração vertical, para a pílula continuar encostada mesmo se a barra de tarefas mudou de tamanho.
- **Monitor desconectado**: como na spec 002, o notch vai para o monitor principal, e a borda vira `top` (caso de borda da spec).
- **Preferência combinada inválida**: `mode: "hover"` com `edge: "free"` (arquivo editado à mão) resolve para a borda mais próxima.
- **Margem transparente**: encostada, a margem da janela do lado da borda fica fora da tela, como já acontece perto das bordas.

## R8. Opacidade em repouso

- **Decisão**: a opacidade do tema (`opacity`, que já existe, faixa 0,2 a 1,0) é o padrão, **arredondada a 10% e limitada a 30%–100%** (um tema com 0,2 vira 30%; 0,85 vira 90%). A escolha nas Configurações (30% a 100%, passos de 10%) vale sobre ele. Com o mouse sobre o notch ou o card aberto, 100%.
- **Aviso**: as contas de contraste do tema (`worst_contrast` do texto, 4,5:1, e `usage_contrast_ok` do anel, 3:1, specs 002 e 003) são refeitas com a opacidade em repouso resolvida; se alguma falhar, as Configurações mostram o aviso, com texto próprio, e o aviso da bandeja passa a usar a mesma opacidade.

**Implementação (28/12/2026)**: o aviso de contraste baixo do texto e do anel é calculado com a opacidade em repouso escolhida e aparece ao lado do controle de opacidade. O aviso de tema da seção Notch fica só com o contraste do card, que não usa a opacidade do notch. Com as cores do tema padrão, o aviso aparece abaixo de 90%.
