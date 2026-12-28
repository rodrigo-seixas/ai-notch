# Pesquisa: spec 006, formas do notch

## R1. Onde a forma é decidida

**Decisão**: o Rust calcula a forma efetiva e manda pronta no `NotchState` (`shape`).
- A regra é: preferência do usuário, se houver; senão a do tema; senão `pill`.
- A Gota com o notch solto (`edge = free`) vira `pill` (esclarecimento de 28/12/2026).
- O tamanho da janela depende da forma, e quem calcula o tamanho é o Rust (`placement::layout_for`). Decidir a forma no mesmo lugar evita que o frontend desenhe uma forma numa janela feita para outra.

**Alternativas descartadas**: decidir no frontend. A janela teria um quadro com o tamanho errado até o Rust saber da troca.

## R2. Cliques fora da forma

**Decisão**: a região da janela (`SetWindowRgn`) segue o contorno da forma ampliado pela margem do layout, que já é o alcance da sombra (spec 002).
- Pílula e Cartão: `CreateRoundRectRgn`. A função recebe o **diâmetro** da elipse do canto, `2 × (raio + margem) × escala`, e exclui a última linha e a última coluna, como `CreateRectRgn`.
- Gota: `CreatePolygonRgn` com o contorno amostrado, com cerca de 8 pontos por curva. O contorno ampliado soma a margem ao raio das curvas convexas e usa `max(f − margem, 0)` nos ombros côncavos. No lado colado na tela, o polígono vai até a borda da janela.
- A região passa a ser aplicada sempre que o notch está visível, também no topo. Toda mudança de tamanho chama `sync_region` depois de `set_size`, para não haver um quadro cortado.
- Card de detalhes aberto: a janela inteira, como hoje.
- Escondido: só o traço, como hoje.

**Por que ampliar**: a região corta o que é desenhado fora dela. Sem a margem, a sombra sumiria.

**Custo**: sobra uma faixa em volta da forma que ainda segura cliques, da largura da margem do layout (10 px no tema padrão). Hoje toda a margem da janela segura cliques, inclusive os cantos transparentes da pílula. Então a mudança só melhora.

**Alternativas descartadas**:
- `WS_EX_TRANSPARENT` alternado pela posição do cursor: precisaria ler o cursor o tempo todo, o que o princípio IV não permite.
- `WM_NCHITTEST` com `HTTRANSPARENT`: só passa o clique para janelas da mesma thread, não para outros apps.

## R3. Desenho da Gota

**Decisão**: a Gota é um SVG (`<path>`) atrás do conteúdo, com o fundo, a borda e a sombra do tema (`filter: drop-shadow`).

**Contorno** encostado no topo, com `w` a largura do corpo, `h` a altura, `f` o raio do ombro e `r = min(w / 2, h − f)` o raio dos cantos de baixo (corrigido na revisão de QA):
- Sai da borda com dois ombros côncavos de raio `f`, um de cada lado. A largura na borda é `w + 2f`.
- Desce reto pelos lados do corpo, por `h − f − r` (zero ou mais).
- Fecha embaixo com dois quartos de círculo de raio `r`, ligados por um trecho reto de `w − 2r` quando o corpo é mais largo que `2r`. Com `w = 2r`, o fundo é um semicírculo.

**Retângulo de referência**: `layout.pill` é o retângulo da Gota inteira, com a largura na borda (`w + 2f`) e a altura `h`. O traço do modo escondido, a janela e o card usam esse retângulo, e a sombra cabe na margem.

Na base, o mesmo contorno vale espelhado. O lado colado na borda da tela não tem borda nem sombra, como o traço (spec 004b).

**Consistência**: o caminho SVG sai de `shapePath.ts`, e o polígono da região sai de `placement.rs`. Os dois são conferidos contra `tests/fixtures/shape-drop-cases.json`, que guarda a largura na borda, a largura do corpo, a altura total e o ponto mais baixo para cada escala. É o mesmo padrão de `strip-width-cases.json`.

**Alternativas descartadas**: `clip-path: path()`. A borda e a sombra do CSS não seguem o recorte.

## R4. Tamanho do Cartão

**Decisão**: a altura é `2 × padding + linhas × rowHeight`, e a largura é `shapes.card.width`. Tudo vem do tema e é multiplicado pela escala do notch.
- O número de linhas é o de IAs que aparecem no notch, com no mínimo 1 para o aviso "AI Notch".
- O Rust conta as IAs com a mesma regra de `notchProviders` (spec 005): o Claude aparece quando já houve tentativa; o Codex, nos estados `ok`, `stale`, `backoff` e `needsAuth`. A regra fica em `provider.rs`. Ela é conferida contra a do frontend por `tests/fixtures/notch-rows-cases.json`.
- A conta é refeita quando um retrato de provedor muda. O layout e a região mudam junto, e o frontend desenha a partir de `NotchState.rows`. Assim a janela nunca tem um quadro com o número de linhas errado.
- Limite de 1 a 4 linhas, com 1 para o aviso "AI Notch".

**Alternativa descartada** (revisão de QA): o frontend informar o número por um comando. Até a resposta chegar, o Cartão seria desenhado numa janela do tamanho errado.

**Linha**: o anel, o nome da IA, o percentual e "reinicia HH:MM".
- A hora é a da janela que o anel mostra, achada pelo rótulo dela em `windows`.
- Sem anel, a linha mostra o texto de estado que a pílula já usa, por exemplo "Login" ou "Entre no Codex". Nunca mostra 0% (princípio III).

## R5. Gota com várias IAs

**Decisão**:
- Com 1 IA, o corpo tem `shapes.drop.width`.
- Com 2 IAs, tem `shapes.drop.widthTwo`.
- Com 3 ou mais, a Gota volta à largura de 1 IA. Ela mostra a IA de maior percentual entre as que têm anel, mais um "+N" discreto. O `aria-label` diz "e mais N IAs no card".
- Uma IA sem anel não conta como maior consumo. Se nenhuma tiver anel, a Gota mostra a primeira na ordem de sempre.

O número de IAs também vem de `NotchState.rows`. Sem nenhuma IA, a Gota mostra "AI Notch" na largura de 1 IA.

## R6. Efeitos e modo escondido

**Decisão**: nada muda nos efeitos.
- Eles animam o `.notch`, que passa a conter o SVG da Gota. A forma inteira anima junta.
- O traço do modo escondido continua centrado na largura da forma (`layout.pill`).
- No Zoom, a origem continua no centro da borda.

## R7. Regras cruzadas do tema

**Decisão**: além das faixas de cada campo, o tema é recusado quando a forma não cabe o anel e o texto. O aviso cita o campo:
- `shapes.card.rowHeight` precisa ser ≥ `font.size × 1,6`;
- `shapes.drop.height − shapes.drop.shoulderRadius` precisa ser ≥ `font.size × 1,6`, e `h − f` também precisa ser ≥ 12, para a ponta ter raio;
- `shapes.drop.width` precisa ser ≥ `font.size × 4`;
- `shapes.drop.widthTwo` precisa ser ≥ `shapes.drop.width`.

Com o tema padrão (fonte de 15,6), os limites são 25 px para a linha e para a altura útil da gota, e 63 px para a largura. Os padrões passam com folga.

## R8. Card de detalhes nas formas estreitas

**Decisão**: a janela fechada tem no mínimo `200 × escala + 2 × margem` de largura, com a forma centralizada.
- Hoje o card fica limitado à largura da janela fechada (`card_placement`). Na Gota com 1 IA, isso daria um card de 116 px.
- Com a região nova, a sobra é transparente e não segura cliques. Então a janela pode ser mais larga que a forma sem custo para quem usa.

**Alternativa descartada**: crescer a janela na largura ao abrir o card. Isso mexeria em `card_placement` e no arraste, e a sobra transparente já resolve.
