# Pesquisa: spec 004b

## R1. Traço mais grosso, mais curto e com borda

**Decisão**:
- O limite da região do traço sobe de 5 para 8 px físicos (`STRIP_REGION_PX`).
- A espessura padrão do tema sobe de 3 para 5, com faixa de 1 a 8.
- A largura passa a ser `stripLength × largura da pílula`, centralizada, com padrão de 0,5 e faixa de 0,2 a 1,0. A região do Windows usa a mesma largura, então fora do traço os cliques passam.
- A borda de destaque tem 1 px físico na cor `stripBorderColor` (padrão `#FFFFFF66`), só nos três lados que ficam para a tela. O lado encostado na borda da tela fica reto e sem destaque. O miolo continua com `stripColor`.
- Os cantos do lado de fora são arredondados com raio igual à espessura desenhada.
- **Ajuste do teste de 28/12/2026:** a primeira versão (5 px, `box-shadow` em volta toda e cantos de 1 px) ficou "muito retangular". A espessura padrão subiu 20%, para 6, e a borda e os cantos passaram para o lado de fora.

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

**Decisão**: o atalho é registrado com `RegisterHotKey` na janela do notch, com o id fixo `HOTKEY_ID` e `MOD_NOREPEAT`.
- **Thread:** os comandos síncronos do Tauri e o `setup` já rodam na thread principal, que é a dona da janela. Por isso o registro é chamado direto, sem `run_on_main_thread`; esperar a resposta dele travaria.
- **Ordem ao trocar:** `UnregisterHotKey` do atual, depois `RegisterHotKey` do novo; se falhar, registra o anterior de novo e devolve `in_use`. Gravar a mesma combinação, então, nunca dá `in_use`.
- **No subclass:** o `WM_HOTKEY` com `wparam == HOTKEY_ID` só agenda a ação (spawn mais `run_on_main_thread`) e retorna 0. Ali dentro não se pega o `Mutex<NotchRuntime>` nem se mexe na janela, porque a mensagem também chega dentro do laço modal do arraste.
- **Falha na abertura:** o resultado do registro feito no `setup` fica guardado no runtime e aparece como `shortcutError: "in_use"` nas Configurações. É o único caminho realista de "em uso", porque combinações de outros apps nem chegam à página de gravação.
- **Gravação:** `pause_shortcut` solta o atalho enquanto a tela grava, e `resume_shortcut` religa ao cancelar. Fechar a janela no meio da gravação (X ou Alt+F4) também religa, pelo evento `Destroyed` da janela de Configurações, que chega na thread principal.
- **Arraste:** "arrastando" é o botão principal do mouse apertado (`GetAsyncKeyState`), respeitando a troca de botões para canhotos (`SM_SWAPBUTTON`).

**Por quê**:
- O plugin `tauri-plugin-global-shortcut` faria o mesmo com mais um crate e outra thread com laço de mensagens (princípio IV).
- A recusa do `RegisterHotKey` é exatamente o aviso de FR-008.

**Alternativas**:
- O plugin oficial: aceitável, mas traz dependência nova e não acrescenta nada para um atalho só.
- Hook de teclado de baixo nível: lê todas as teclas do sistema. Fica rejeitado por privacidade e por CPU.

## R4. Formato do atalho

**Decisão**: o atalho é salvo como texto canônico `Ctrl+Alt+N`.
- A ordem das modificadoras é fixa: Ctrl, Alt, Shift, Win.
- Teclas aceitas: A a Z, 0 a 9 e F1 a F24, menos F12, que fica reservada ao depurador.
- Também são recusados Ctrl+Alt com Q, W, E, C ou 1 a 6, porque no ABNT2 essas teclas são o AltGr.
- O frontend grava a partir de `KeyboardEvent.code` e manda o texto ao Rust. O Rust valida (FR-007), converte para as flags `MOD_*` e o código virtual da tecla, e devolve sempre o texto canônico. O frontend formata para exibir ("Ctrl + Alt + N").
- **Limitação:** `code` é a posição física da tecla. No ABNT2 e no padrão americano, a letra física e o código virtual batem; em layouts como AZERTY, não. Fica documentado, porque o alvo é o Rodrigo, no ABNT2.

**Por quê**: o texto é legível no `preferences.json` e fácil de testar dos dois lados.

## R5. Alternar pelo atalho

**Decisão**: a função pura `shortcut_action(prefs, dragging) -> Action`, no Rust, escolhe o que fazer:
- Arrastando (botão do mouse pressionado sobre o notch): `Ignore`.
- `visible = false`: reusa `toggle_visibility`, e com isso a bandeja e as Configurações acompanham. No modo escondido, pede ao notch para aparecer inteiro.
- Modo sempre visível com o notch à mostra: `toggle_visibility`, que esconde.
- Modo escondido: evento `notch://shortcut` para a máquina de aparecer.

Na máquina, `shortcutToggle()` usa uma flag própria, `shortcutHold`, separada do `hold` do card:
- Escondido, em `arming` ou em `hiding`: aparece e liga `shortcutHold`, para não sumir sem o mouse.
- Visível, pelo atalho ou pelo mouse: esconde já, ignorando `hold`, e fecha o card.
- Com `shortcutHold` ligado, o mouse entrar e depois sair desliga a flag e volta à regra normal de sumir.
- Fechar o card (`setHold(false)`) não mexe em `shortcutHold`.

## R6. Zoom e Desfoque

**Decisão**:
- **Zoom:** `transform: scale(0.6)` com `transform-origin` no centro da borda onde o notch está (topo ou base), mais o Fade.
- **Desfoque:** `filter: blur(8px)` mais o Fade.
- Os dois usam a mesma duração e curva do R2. Com o notch visível, `transform: none` e `filter: none`, para o percentual ficar nítido (FR-015).
- Com reduzir movimento, a duração é 0, como na spec 004.

**Risco**: o `filter: blur` num WebView2 com janela transparente pode custar GPU durante os 320 ms.
- O filtro é uma transição contínua, como o Fade, para voltar do ponto onde estava quando o mouse sai e entra no meio do efeito. Uma animação com `@keyframes` recomeçaria do zero.
- Na fase `hidden`, o notch fica com `visibility: hidden` e não é pintado, então o filtro não custa nada em repouso. *(Ajuste da implementação: o plano previa tirar o filtro em `hidden`, mas aí a entrada não teria de onde partir.)*
- A medição do quickstart é feita com Desfoque escolhido e o notch escondido.
