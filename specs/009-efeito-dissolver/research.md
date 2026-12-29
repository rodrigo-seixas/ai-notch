# Pesquisa: Efeito Dissolver

## R1. Como desenhar os grãos

**Decisão**: filtro SVG aplicado ao notch durante a animação: `feTurbulence` (ruído fixo, semente fixa) → o ruído vira máscara de alfa (`feColorMatrix`) → um limiar (`feComponentTransfer`/`feFuncA` linear com inclinação alta) → `feComposite operator="in"` com o próprio notch. O progresso `p` (0 escondido, 1 visível) move o limiar: o `intercept` vale `-slope × t`, com `t = 0,8 − 0,6 × p`.

**Por quê**: roda no compositor do WebView2 sem imagem extra, vale para qualquer forma (pílula, cartão e gota em SVG) e para a sombra, e o resultado parece areia. Protótipo conferido com Playwright em 28/12/2026.

**Alternativas**: máscara CSS com imagem de ruído (não tem limiar em CSS; precisaria de várias imagens); canvas com partículas (mais código, mais CPU, e o conteúdo é HTML); `mask-image` animada em degradê (parece um apagar, não grãos).

## R2. Como animar

**Decisão**: o React troca o atributo `intercept` a cada quadro (`requestAnimationFrame`) só enquanto o efeito corre. A lógica fica numa classe pura (`DissolveAnimator` em `src/notch/dissolve.ts`) com relógio injetável, para os testes: guarda o progresso atual, e uma inversão no meio parte dele, com o tempo proporcional ao caminho que falta (FR-004). Com `p = 1` o filtro sai do notch; com `p = 0` o notch fica `visibility: hidden`, como no Desfoque (FR-006).

**Por quê**: atributo de filtro SVG não tem transição em CSS. O laço só existe durante os 320 ms. O efeito roda em `useLayoutEffect`, para a classe nova e o filtro entrarem no mesmo quadro (revisão de QA). A região do filtro tem margem larga, para a sombra do tema não ser cortada.

## R3. Preferência e Rust

**Decisão**: `Effect::Dissolve` (`"dissolve"`) no `theme.rs`; a leitura tolerante das preferências já ignora valores desconhecidos. O teste de hoje que usa `"dissolve"` como valor inválido passa a usar outro texto.

## R4. Reduzir movimento

**Decisão**: `revealDuration` já devolve 0 com o "Efeitos de animação" desligado; o animador com duração 0 vai direto ao fim, sem filtro.
