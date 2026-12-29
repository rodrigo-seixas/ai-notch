# Pesquisa: Formas novas, até 3 IAs e ícones oficiais

## R1. Geometria das formas com partes (Furo, Dividido, Líquido)

**Decisão**: o retângulo da forma (o `pill` do layout) cobre todas as partes. As partes têm a mesma largura e ficam lado a lado com um espaço (`gap`) fixo do tema: `largura = n × parte + (n − 1) × gap`, com `n = min(IAs, 3)` e pelo menos 1. A mesma conta existe no Rust (`parts_geometry`) e no frontend (`partsGeometry`), conferida pela fixture comum `tests/fixtures/shape-parts-cases.json`, como foi feito com a Gota.

Medidas padrão do tema (`shapes`), em px lógicos na escala 1:
- `punch`: `size` 44 (diâmetro), `gap` 12.
- `split`: `size` 104 (largura de cada pílula), `gap` 12; altura e raio vêm de `size.height`.
- `liquid`: `size` 96 (largura de cada bolha), `gap` 6; altura de `size.height`. O espaço pequeno deixa o filtro juntar as bolhas.

**Alternativa**: o Rust mandar a lista de partes no estado. Descartada: o `Layout` é `Copy` e é usado em muitos lugares; a fixture comum já garante as duas contas iguais.

## R2. Região de clique com partes separadas

**Decisão**: `Region::Union(Vec<Region>)`, juntada no Windows com `CombineRgn(RGN_OR)`. Furo: uma elipse arredondada (`RoundRect` com diâmetro igual ao lado) por círculo. Dividido: um `RoundRect` por pílula. Líquido: um `RoundRect` por bolha e um retângulo de ponte entre bolhas vizinhas (metade da altura, centrado), porque o filtro liga as bolhas. Cada parte é ampliada pela margem da sombra nos lados de fora, como as outras formas. Nos lados que dão para outra parte, a região para na borda da parte (menos a coluna que o `CreateRoundRectRgn` inclui), e o espaço visível inteiro fica fora: o clique ali passa (FR-006, revisão de QA). A sombra desses lados fica cortada na borda; no tema padrão ela é quase só desfoque e mal aparece.

## R3. Líquido

**Decisão**: duas camadas dentro do notch. Embaixo, as bolhas (só o fundo) num contêiner com o filtro SVG "goo" (`feGaussianBlur` + `feColorMatrix` que endurece o alfa), que cria as pontes entre bolhas próximas. Em cima, o conteúdo (anéis), sem filtro. Ao esconder, cada bolha e o seu conteúdo vão para o centro (`translateX` com a distância até o centro, numa variável CSS por bolha) e somem com o fade; ao aparecer, o contrário. A animação é a `transition` de CSS já usada pelos efeitos, com a mesma duração, então parada não há laço nenhum (FR-005). A camada filtrada só tem fundo estático, e o navegador só a redesenha quando ela muda.

**Alternativa**: um caminho SVG calculado para a forma fundida. Descartada: muito mais conta para o mesmo resultado.

**Limites do Líquido**: as bolhas não têm a borda do tema, e o filtro deixa o fundo opaco mesmo quando o tema tem transparência. Registrado aqui como decisão de desenho; a forma Dividido mantém borda e transparência. Sem sombra no tema, o filtro recebe uma sombra vazia (`--notch-parts-shadow`), porque `none` depois do `url()` invalidaria a regra.

**Entrada e saída de uma IA**: a bolha nova sai do centro (`@starting-style`) e as outras andam até o novo lugar (transição de `left` e `width`). O mesmo vale ao abrir o app no modo sempre visível.

**Risco**: o filtro fica ligado parado. O Rodrigo confere memória e CPU (SC-002); se pesar, o filtro passa a valer só durante a animação, com o fundo parado desenhado como no Dividido.

## R4. Até 3 IAs

**Decisão**: o tema ganha `size.widthThree` (Pílula, padrão 320) e `shapes.drop.widthThree` (Gota; ausente, `widthTwo` mais 1,7 vez o que a Gota cresce de 1 para 2 IAs, 247 no tema padrão). As formas com partes crescem pela conta de R1. Com 4 IAs ou mais, fora o Cartão, aparecem as 2 de maior uso e uma parte "+N" (a mesma regra da Gota hoje, que passa a valer a partir de 4).

## R5. Ícones oficiais

**Decisão**: os desenhos do Claude, do Codex, do GitHub Copilot e do Grok (os dois últimos já prontos para quando esses provedores chegarem) do pacote Lobe Icons (`@lobehub/icons-static-svg` 1.107.0, licença MIT), copiados como dados de caminho SVG para `src/notch/providerLogos.ts`, com a licença e a origem no topo do arquivo e no `THIRD-PARTY-NOTICES.md`. Sem o pacote inteiro (princípio IV). A licença vai junto com o app em dois lugares: o comentário `/*! ... */` no topo do arquivo, que o build mantém, e o texto que o instalador mostra (`src-tauri/windows/instalador-aviso.txt`). Cores: Claude laranja `#D97757`; Codex no degradê azul do desenho original; Copilot e Grok, monocromáticos, na cor do texto do tema. O README diz que as marcas são da Anthropic e da OpenAI e que o app só as usa para identificar o serviço.

**Alternativas**: Simple Icons (CC0) tem o Claude, mas não tem o da OpenAI/Codex.

## R6. Ícones do menu

**Decisão**: cada ícone Lucide fica num quadrado de 26 px com cantos de 7 px, degradê de cima para baixo na cor da seção, brilho interno no topo (`inset` claro) e sombra curta embaixo, e o desenho em branco. As cores têm contraste de pelo menos 3:1 com o branco do desenho (componente gráfico, WCAG 1.4.11). O texto da seção continua na cor do sistema.
