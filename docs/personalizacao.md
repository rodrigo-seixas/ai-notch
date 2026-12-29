# Personalização do notch: levantamento e plano

_Levantamento feito pelo Rodrigo em 24/12/2026. Status em 28/12/2026: P01, P02, P04a e P05 entregues; P03 entregue de forma provisória; P04 entregue sem a dissolução (specs 004 e 004b); primeira leva de P08 (pílula, cartão e gota) na spec 006._

## Situação das entregas (28/12/2026)

- **P01, P02 e P04a:** entregues na spec 004, com o traço ajustado na 004b.
- **P03 (atalho):** entregue na spec 004b, versão 0.7.0. O atalho mostra e esconde o notch. O Rodrigo testou e aprovou para manter por enquanto, mas disse que **não é nesse formato de funcionalidade que ele vai querer**. Vamos voltar nele mais para a frente, com uma spec própria, começando por entender o que ele espera do atalho.
- **P04 (efeitos):** Fade e Deslizar entregues na spec 004; Zoom e Desfoque na 004b, versão 0.7.1. Dissolver na spec 009 (versão 0.10.0).
- **P05 e P06:** entregues na spec 002.
- **P08 (formas), primeira leva:** Pílula, Cartão (versão 0.8.0) e Gota (versão 0.8.1), na spec 006. A forma vem do tema e o usuário escolhe nas Configurações. Furo na tela, Dividido e Líquido na spec 010 (versão 0.10.0), com até 3 IAs em todas as formas. A pílula expandida saiu dos requisitos (decisão do Rodrigo em 28/12/2026).
- **P07 (ícones), primeira parte:** ícones oficiais das IAs nos anéis e no card (spec 010). Falta a imagem escolhida pelo usuário.
- **Próximas:** ver `docs/backlog-proximos.md` (pedidos de 28/12/2026), o notch vertical nas laterais, o resto de P07 (ícone escolhido pelo usuário) e as fontes (P09).

A personalização é o principal diferencial do AI Notch em relação ao CodeNotch, que inspirou o projeto. Por isso ela virou o princípio VII da constituição: nenhum valor visual ou de comportamento do notch fica fixo no código, e o tema padrão é só um tema entre outros.

## O que o Rodrigo espera (decidido)

| ID | Área | Requisito, nas palavras do levantamento |
|---|---|---|
| P01 | Visibilidade | O notch pode ficar escondido e só aparecer ao passar o mouse num local específico da tela. **Obrigatório antes do lançamento (26/12/2026).** Referência mostrada pelo Rodrigo: escondido, fica só um traço preto fino, quase imperceptível, na borda da tela; ao passar o mouse sobre ele, o notch completo aparece com as informações. |
| P02 | Visibilidade | O notch pode ficar visível o tempo todo. |
| P03 | Visibilidade | O notch pode aparecer por um atalho de teclado que o próprio usuário configura. |
| P04 | Efeitos | Ao aparecer (e ao sumir), o notch pode ter vários efeitos à escolha do usuário: fade, deslizar a partir da borda, zoom, desfoque e dissolução. |
| P04a | Opacidade | O usuário escolhe a opacidade do notch em repouso (o que no levantamento aparecia como "transparência"). |
| P05 | Tamanho | Com o notch visível, o usuário aumenta ou diminui o tamanho. |
| P06 | Posição | O usuário arrasta o notch para qualquer lugar da tela, e a posição fica salva. |
| P07 | Ícones | O ícone de cada IA pode ser o ícone oficial ou uma imagem escolhida pelo usuário. |
| P08 | Forma | Várias formas: pílula, ~~pílula expandida~~ (removida em 28/12/2026), cartão expandido, gota (teardrop/waterdrop, que também cobre a "bolha d'água"), furo na tela (punch-hole), dividido (split/dual pill) e líquido (gooey/metaball). A primeira versão sai com menos formas, mas **todas precisam estar prontas antes do lançamento**. |
| P09 | Fonte | A fonte do consumo pode ser escolhida entre algumas opções, e o usuário pode importar outras. |
| P10 | Card de detalhes | Ao passar o mouse sobre uma IA, abre um card com informações detalhadas. |
| P11 | Card de detalhes | O card também poderá ser personalizado no futuro. |

## Viabilidade técnica (proposta, a confirmar nas specs)

| ID | Como dá para fazer no Tauri 2 | Cuidado |
|---|---|---|
| P01 | Uma faixa fina e invisível na borda escolhida, ou leitura da posição do cursor, dispara a exibição. A janela do notch é transparente e deixa o clique passar quando está escondida. | Não pode atrapalhar cliques em outros apps nem consumir CPU com leitura constante do cursor. |
| P02 | Janela sem borda, transparente e sempre por cima. | Esconder quando houver um app em tela cheia (jogos, apresentações), como opção. |
| P03 | Plugin oficial de atalhos globais do Tauri. | Conflito com atalhos de outros apps: o app avisa quando o atalho já estiver em uso. |
| P04 | Animações em CSS (opacidade, escala, deslize, desfoque) e efeitos em SVG ou canvas para a dissolução. | Respeitar a opção do Windows "mostrar animações" (reduzir movimento). |
| P05 | Escala única aplicada a todo o notch. | Limites mínimo e máximo para o percentual continuar legível (princípio III). |
| P06 | Arrastar a janela e salvar posição e monitor. | Vários monitores, escalas de DPI diferentes e monitor desconectado (voltar para a tela principal). |
| P07 | Importar PNG ou SVG para a pasta de dados do app. | SVG pode conter código: exibir sempre como imagem, nunca embutido no HTML, ou converter para PNG ao importar. |
| P08 | Formas desenhadas em SVG; a forma líquida usa um filtro de SVG (desfoque + limiar). | Cada forma precisa acomodar de 1 a 4 IAs e o card de detalhes. |
| P09 | Fontes incluídas no app (com licença livre) e importação de arquivos de fonte locais. | Licença das fontes incluídas; validar o arquivo importado. |
| P10 | Card em uma janela própria ou dentro do notch, aberto no hover. | O card não pode ser cortado na borda da tela. |

## Plano em specs (proposta)

A ideia é que a personalização não vire uma reforma no fim do projeto. A spec do notch já nasce com o modelo de tema completo, e as opções vão sendo expostas em specs pequenas.

| Spec | Conteúdo | Requisitos |
|---|---|---|
| 001 | Esqueleto instalável (em andamento) | Nenhum (sem layout) |
| 002 | Notch base com o **modelo de tema** completo por trás: tema padrão em forma de pílula, sempre visível, tamanho ajustável, arrastar e salvar posição | P02, P05, P06 e a base de todos os outros |
| 003 | Primeiro provedor (Claude) e card de detalhes básico no hover | P10 |
| 004 | Tela de aparência + visibilidade (hover numa área, atalho configurável) + efeitos de entrada e saída + opacidade | P01, P03, P04, P04a |
| 005 | Formas do notch (primeira leva: pílula, cartão expandido e gota; as demais até o lançamento) | P08 |
| 006 | Ícones e fontes personalizados, com importação | P07, P09 |
| Futuro | Personalização do card de detalhes, temas salvos e compartilháveis | P11 |

Recomendação: fazer as specs 004 a 006 antes de adicionar Codex, Copilot e Grok, porque a personalização é o diferencial e um provedor já basta para validar o notch.

## Decisões de 24/12/2026

1. Bolha d'água e gota são a mesma forma: fica "gota" (teardrop/waterdrop).
2. Os efeitos de entrada e saída são os visualmente distintos: fade, deslizar, zoom, desfoque e dissolução. Esmaecer e desvanecer ficam cobertos pelo fade.
3. Transparência é só a opacidade do notch em repouso (P04a), não um efeito.
4. A primeira versão pode ter menos formas; o conjunto completo é requisito para o lançamento.

## Perguntas em aberto

1. **Área de hover e posição (P01):** decidido em 26/12/2026: o notch pode ficar em qualquer borda da tela (topo, base, esquerda ou direita); o usuário arrasta para a borda que quiser, e nas laterais ele fica na vertical, como na referência. O traço de hover fica na borda onde o notch está. Fica para a spec 004 definir como o notch "gruda" na borda ao soltar e o formato vertical.
2. **Tamanho (P05):** decidido na spec 002 (26/12/2026): arrastando as pontas do notch (laterais e cantos) ou pelos botões da tela de Configurações. Com o notch na vertical (spec 004), as pontas passam a ser em cima e embaixo.
3. **Tela de Configurações:** hoje abre no centro da tela principal. Com o notch em outro monitor, abrir perto dele? (anotado para a spec 004)
