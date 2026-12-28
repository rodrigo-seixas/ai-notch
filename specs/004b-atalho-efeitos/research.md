# Pesquisa: spec 004b

## R1. Traço mais grosso, mais curto e com borda

**Decisão**:
- O limite da região do traço sobe de 5 para 8 px físicos (`STRIP_REGION_PX`).
- A espessura padrão do tema sobe de 3 para 5, com faixa de 1 a 8.
- A largura passa a ser `stripLength × largura da pílula`, centralizada, com padrão de 0,5 e faixa de 0,2 a 1,0. A região do Windows usa a mesma largura, então fora do traço os cliques passam.
- A borda de destaque é um `box-shadow` interno de 1 px na cor `stripBorderColor` (padrão `#FFFFFF66`). O miolo continua com `stripColor`.

**Por quê**:
- O Rodrigo não achava o traço sobre o papel de parede escuro.
- O miolo escuro já funciona sobre fundo claro, e a borda clara resolve o fundo escuro sem mudar o visual sobre fundo claro.
- 8 px ainda deixa o cursor chegar às abas do navegador logo abaixo (SC-003 passa para 9 px).

**Alternativas**:
- Um traço todo claro: some sobre fundo branco.
- Uma sombra externa: sai da região e seria cortada.

## R2. Fade perceptível

**Decisão**:
- `effectMs` padrão sobe de 180 para 320 ms, e o teto continua em 1000.
- A curva de opacidade passa de `ease` para `cubic-bezier(0.4, 0, 0.2, 1)`, que é lenta no fim e deixa o rastro visível.

**Por quê**:
- 180 ms é perto do limite em que a troca parece seca.
- As transições em CSS já recomeçam do valor atual quando o alvo muda, então FR-005 vem de graça. Um teste confere que a classe só troca, sem reiniciar a animação.

**Alternativas**:
- Uma animação com `@keyframes`: recomeça do zero quando interrompida, o que viola FR-005.

## R3. Atalho global sem dependência nova

**Decisão**:
- O atalho é registrado com `RegisterHotKey` na janela do notch, com `MOD_NOREPEAT`.
- A mensagem `WM_HOTKEY` chega ao subclass que a janela já tem (spec 004, R1). O subclass chama uma função guardada num `OnceLock`, que emite o evento para o notch.
- O registro roda na thread principal (`run_on_main_thread`), que é a dona da janela.
- Quando o sistema recusa o registro (combinação em uso ou reservada), o comando devolve o erro `in_use`, e o atalho anterior volta a ser registrado.

**Por quê**:
- O plugin `tauri-plugin-global-shortcut` faria o mesmo com mais um crate e outra thread com laço de mensagens (princípio IV).
- A recusa do `RegisterHotKey` é exatamente o aviso de FR-008.

**Alternativas**:
- O plugin oficial: aceitável, mas traz dependência nova e não acrescenta nada para um atalho só.
- Hook de teclado de baixo nível: lê todas as teclas do sistema. Fica rejeitado por privacidade e por CPU.

## R4. Formato do atalho

**Decisão**: o atalho é salvo como texto no formato `Ctrl+Alt+N`.
- A ordem das modificadoras é fixa: Ctrl, Alt, Shift, Win.
- Teclas aceitas: letras de A a Z, dígitos de 0 a 9 e F1 a F24.
- O frontend grava a partir de `KeyboardEvent.code` (independe do layout ABNT) e manda o texto ao Rust.
- O Rust valida (FR-007: ao menos uma modificadora) e converte para as flags `MOD_*` e o código virtual da tecla.

**Por quê**: o texto é legível no `preferences.json` e fácil de testar dos dois lados.

## R5. Alternar pelo atalho

**Decisão**:
- No modo escondido, o atalho manda o evento `notch://shortcut` ao notch.
- A máquina de aparecer ganha `shortcutToggle()`: estando escondido, aparece e segura (como o toque, mas sem tempo); estando visível pelo atalho, solta e volta ao traço. Se o mouse entrar e sair depois, a regra normal de sumir vale.
- Com `visible = false`, ou no modo sempre visível, o atalho alterna `visible` como o item da bandeja.
- Com o card aberto, esconder fecha o card. Durante o arraste, o evento é ignorado.

## R6. Zoom e Desfoque

**Decisão**:
- **Zoom:** `transform: scale(0.6)` com `transform-origin` no centro da borda onde o notch está (topo ou base), mais o Fade.
- **Desfoque:** `filter: blur(8px)` mais o Fade.
- Os dois usam a mesma duração e curva do R2. Com o notch visível, `transform: none` e `filter: none`, para o percentual ficar nítido (FR-015).
- Com reduzir movimento, a duração é 0, como na spec 004.

**Risco**: o `filter: blur` num WebView2 com janela transparente pode custar GPU durante os 320 ms. É aceitável, porque só acontece durante a transição. A medição de CPU fica no quickstart.
