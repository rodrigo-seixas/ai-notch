# Especificação da Feature: Traço mais fácil de achar, atalho de teclado e novos efeitos

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-28

**Status**: Rascunho para revisão do Rodrigo

**Entrada**: descrição do usuário: "Spec 004b do AI Notch, segunda fatia da personalização (plano combinado com o Rodrigo em 28/12/2026): os ajustes pedidos no teste da v0.6.0 (traço escondido mais grosso, com uma borda mais clara de destaque, e mais curto; fade mais perceptível), o atalho de teclado configurável para mostrar o notch (P03) e os efeitos zoom e desfoque (parte de P04). Ficam de fora a dissolução, as bordas laterais com o notch na vertical (depois das formas) e as formas."

## Contexto

A spec 004 entregou o modo escondido, o notch grudando no topo ou na base, os efeitos Fade e Deslizar e a opacidade em repouso (v0.6.0). No teste do Rodrigo em 28/12/2026, o modo escondido funcionou, mas:

- o traço ficou invisível demais: "quase não consigo achar";
- o traço é largo demais para um notch escondido;
- o Fade é fraco: "quase não dá para perceber que é um fade".

Esta spec corrige esses três pontos e traz o que a 004 deixou para depois: o atalho de teclado (P03 de [docs/personalizacao.md](../../docs/personalizacao.md)) e os efeitos zoom e desfoque (parte de P04). A dissolução fica para o fim do plano, porque custa bem mais que os outros efeitos. As bordas laterais com o notch na vertical ficam para depois das formas, porque um notch vertical muda a geometria de cada forma (decisão do Rodrigo em 28/12/2026).

## Esclarecimentos

### Sessão 2026-12-28

- P: O que entra na 004b? → R: os três ajustes do teste da v0.6.0, o atalho de teclado e os efeitos zoom e desfoque. A dissolução e as laterais ficam de fora (plano aceito pelo Rodrigo em 28/12).
- P: A versão sai num PR só? → R: não. A 0.7.0 sai em 2 ou 3 PRs pequenos, cada um com o seu teste no Windows, na ordem das histórias.

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Achar o traço do notch escondido sem procurar (Prioridade: P1)

Com o modo escondido, o Rodrigo bate o olho na borda e vê onde o notch está. O traço é um pouco mais grosso que hoje, tem uma borda de cor mais clara que o destaca de fundos escuros e claros, e é mais curto que o notch, centralizado onde o notch fica. Quando o notch aparece ou some com Fade, a transição é perceptível.

**Por que esta prioridade**: o modo escondido é obrigatório para o lançamento (P01), e um traço que não se acha deixa o modo inútil. São ajustes pequenos sobre o que já funciona.

**Teste independente**: com o modo escondido no topo, sobre um papel de parede escuro e depois sobre uma janela branca, o Rodrigo acha o traço em até 2 segundos; o notch aparece ao parar o mouse sobre ele; o Fade é visto como transição, não como troca seca.

**Cenários de Aceitação**:

1. **Dado** o modo escondido, **Quando** o notch está escondido sobre um fundo escuro, **Então** o traço aparece com a borda clara de destaque e é visível sem procurar.
2. **Dado** o modo escondido, **Quando** o notch está escondido sobre um fundo branco, **Então** o traço continua visível pelo miolo escuro.
3. **Dado** o modo escondido, **Quando** o notch está escondido, **Então** o traço tem a largura definida pelo tema (padrão: metade da largura do notch), centralizado onde o notch fica, e fora do traço os cliques chegam ao app de baixo.
4. **Dado** o traço mais curto, **Quando** o mouse para sobre ele, **Então** o notch aparece como na spec 004, e ao sumir volta para o mesmo traço.
5. **Dado** o efeito Fade, **Quando** o notch aparece ou some, **Então** a transição dura o suficiente para ser percebida (padrão do tema mais longo que o da v0.6.0) e não deixa o notch "piscando" quando o mouse entra e sai rápido.
6. **Dado** a opção do Windows de mostrar animações desligada, **Quando** o notch aparece ou some, **Então** não há animação, como na spec 004.

---

### História de Usuário 2 - Chamar o notch pelo teclado (Prioridade: P2)

O Rodrigo grava um atalho nas Configurações, por exemplo Ctrl+Alt+N. Com o notch escondido, o atalho mostra o notch; apertar de novo o esconde. Com o notch fechado pela bandeja ("Mostrar notch" desligado), o atalho também o mostra.

**Por que esta prioridade**: é o requisito P03 do levantamento, e dá um jeito de ver o consumo sem levar o mouse à borda. Depende só do que já existe.

**Teste independente**: gravar Ctrl+Alt+N nas Configurações; com o notch escondido e outro app em foco, apertar o atalho mostra o notch; apertar de novo esconde; o atalho continua valendo depois de reiniciar o app.

**Cenários de Aceitação**:

1. **Dado** as Configurações abertas, **Quando** o Rodrigo clica em "Gravar atalho" e aperta uma combinação, **Então** a combinação aparece escrita (por exemplo, "Ctrl + Alt + N") e fica salva.
2. **Dado** um atalho salvo e o notch escondido, **Quando** o Rodrigo aperta o atalho com qualquer app em foco, **Então** o notch aparece com o efeito escolhido e fica visível até o atalho ser apertado de novo ou o mouse passar por ele e sair.
3. **Dado** o notch visível pelo atalho, **Quando** o atalho é apertado de novo, **Então** o notch volta ao estado anterior (traço no modo escondido).
4. **Dado** o notch fechado pela bandeja, **Quando** o atalho é apertado, **Então** o notch volta a ficar visível, como se "Mostrar notch" fosse ligado; no modo escondido, ele aparece inteiro (não só o traço).
5. **Dado** uma combinação que outro app já usa, **Quando** o app abre e não consegue o atalho, **Então** as Configurações avisam que o atalho está em uso por outro app; e, ao gravar uma combinação que o sistema recusa, mantêm o atalho anterior com o mesmo aviso.
8. **Dado** o notch mostrado pelo mouse, **Quando** o atalho é apertado, **Então** o notch volta ao traço (o atalho sempre alterna o que está na tela).
6. **Dado** um atalho salvo, **Quando** o Rodrigo clica em "Remover atalho", **Então** o atalho deixa de funcionar e a combinação fica livre para outros apps.
7. **Dado** um atalho salvo, **Quando** o app reabre ou é atualizado, **Então** o atalho volta a funcionar sem nada a fazer.

---

### História de Usuário 3 - Escolher os efeitos zoom e desfoque (Prioridade: P3)

Na lista "Ao aparecer e sumir", além de Nenhum, Fade e Deslizar, o Rodrigo encontra Zoom (o notch cresce a partir do traço) e Desfoque (o notch sai do desfocado para o nítido).

**Por que esta prioridade**: completa a maior parte de P04 com pouco custo; não muda o uso diário como as histórias 1 e 2.

**Teste independente**: escolher Zoom e ver o notch crescer a partir do traço, no topo e na base; escolher Desfoque e ver o notch ganhar nitidez; com animações desligadas no Windows, os dois aparecem sem animação.

**Cenários de Aceitação**:

1. **Dado** o efeito Zoom, **Quando** o notch aparece, **Então** ele cresce a partir da borda onde está (do traço) até o tamanho normal, e ao sumir encolhe de volta para a borda.
2. **Dado** o efeito Desfoque, **Quando** o notch aparece, **Então** ele sai de desfocado e transparente para nítido, e ao sumir faz o caminho inverso.
3. **Dado** qualquer efeito novo, **Quando** o notch está visível, **Então** o percentual e os anéis ficam nítidos e no lugar, como nos outros efeitos.
4. **Dado** a opção do Windows de mostrar animações desligada, **Quando** o efeito é Zoom ou Desfoque, **Então** o notch aparece e some sem animação.
5. **Dado** o efeito escolhido, **Quando** o app reabre, **Então** o efeito continua o mesmo.

---

### Casos de Borda

- Notch na borda de baixo: o traço, o Zoom e o Deslizar partem da borda de baixo, acima da barra de tarefas.
- Escala do notch alterada: o traço acompanha a escala e a largura proporcional; a espessura nunca passa do limite em que cliques logo abaixo deixariam de chegar ao app de baixo (spec 004, SC-003, revisto aqui no SC-003).
- Tema do usuário sem os campos novos: vale o padrão do tema padrão, sem erro.
- Atalho apertado com o card aberto: o notch esconde e o card fecha junto.
- Atalho apertado durante o arraste: ignorado até o arraste terminar.
- Atalho gravado sem tecla modificadora (só uma letra): recusado, porque roubaria a tecla de todos os apps.
- Ctrl+Alt com uma tecla que o AltGr usa no teclado ABNT2 (Q, W, E, C e 1 a 6, que escrevem "/", "?", "°", "₢", "¹", "²", "³", "£", "¢" e "¬"): recusado, porque o Windows trata AltGr como Ctrl+Alt e o atalho roubaria esses caracteres.
- F12: recusada, porque o Windows a reserva para o depurador.
- Gravar de novo a combinação que já é o atalho: aceita, sem aviso de "em uso".
- Durante a gravação, o atalho atual fica desligado, para que apertá-lo chegue à tela de gravação; cancelar a gravação o religa.
- Combinação que outro app pegou primeiro: o Windows não a entrega às Configurações, então a gravação não vê a tecla. A tela de gravação avisa: "se nada aparecer, a combinação pode estar em uso por outro app".
- Outro app passa a usar o mesmo atalho depois de gravado: o app avisa nas Configurações que o atalho não está funcionando, sem travar.
- Mouse entrando e saindo rápido durante o Fade mais longo: o notch inverte a transição de onde está, sem recomeçar do zero.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

**Traço e Fade (História 1)**

- **FR-001**: O traço do notch escondido DEVE ter espessura padrão maior que a da v0.6.0, definida pelo tema, e nunca passar do limite que mantém os cliques abaixo dele chegando ao app de baixo (SC-003).
- **FR-002**: O traço DEVE ter uma borda de destaque de cor mais clara que o miolo, definida pelo tema, visível sobre fundos escuros; o miolo escuro garante a visibilidade sobre fundos claros.
- **FR-003**: A largura do traço DEVE ser uma fração da largura do notch, definida pelo tema (padrão: 50%), centralizada onde o notch fica. Só a área do traço captura o mouse.
- **FR-004**: O Fade DEVE ter duração padrão maior que a da v0.6.0 e uma curva de aceleração que torne a transição perceptível; a duração continua vindo do tema.
- **FR-005**: Uma transição interrompida (o mouse volta enquanto o notch some, ou sai enquanto aparece) DEVE continuar do ponto onde está, sem saltos.

**Atalho de teclado (História 2)**

- **FR-006**: As Configurações DEVEM permitir gravar, trocar e remover um atalho de teclado global para mostrar e esconder o notch. Por padrão não há atalho gravado.
- **FR-007**: O atalho DEVE ter ao menos uma tecla modificadora (Ctrl, Alt, Shift ou Win) e uma tecla comum, e NÃO PODE ser F12 nem Ctrl+Alt com tecla usada pelo AltGr no ABNT2 (casos de borda).
- **FR-008**: Quando o sistema recusar o atalho, na gravação ou ao abrir o app, as Configurações DEVEM avisar que ele está em uso; na gravação, o atalho anterior continua valendo.
- **FR-009**: O atalho DEVE alternar o notch entre visível e o estado de repouso do modo atual: no modo escondido, entre aparecer e voltar ao traço; com o notch fechado pela bandeja, ele volta a ficar visível.
- **FR-010**: O atalho DEVE funcionar com qualquer app em foco e NÃO DEVE tirar o foco do app em uso. Durante o arraste do notch, o atalho é ignorado.
- **FR-010a**: A gravação DEVE ser usável só pelo teclado: Tab e Shift+Tab nunca são capturados, Esc e a perda de foco cancelam, e as modificadoras sozinhas não encerram a gravação.
- **FR-011**: O atalho DEVE ser salvo e voltar a funcionar sozinho após reinícios e atualizações (princípio VII).

**Efeitos (História 3)**

- **FR-012**: A lista "Ao aparecer e sumir" DEVE oferecer também "Zoom" e "Desfoque".
- **FR-013**: O Zoom DEVE crescer a partir da borda onde o notch está; o Desfoque DEVE passar de desfocado e transparente para nítido.
- **FR-014**: Com a opção do Windows de mostrar animações desligada, todos os efeitos DEVEM aparecer e sumir sem animação (spec 004, FR-014).
- **FR-015**: Os efeitos NÃO PODEM deixar o percentual desfocado, deslocado ou cortado com o notch totalmente visível (princípio III).

**Geral**

- **FR-016**: Os padrões novos (espessura, cor da borda e largura do traço, duração do Fade, duração dos efeitos novos) DEVEM vir do tema, pelo mesmo caminho dos outros valores visuais; temas sem esses campos usam os padrões (princípio VII).
- **FR-017**: Com o notch parado, o app DEVE continuar abaixo de 1% de CPU, e a memória em repouso DEVE continuar abaixo de 50 MB (princípio IV, medição de 28/12: 15 a 23 MB).

### Entidades Principais

- **Traço**: espessura, cor do miolo, cor da borda de destaque e largura relativa ao notch; vem do tema.
- **Atalho de teclado**: a combinação gravada (modificadoras e tecla) ou nenhuma; preferência do usuário.
- **Efeito**: ganha os valores Zoom e Desfoque, ao lado de Nenhum, Fade e Deslizar.

## Critérios de Sucesso *(obrigatório)*

### Resultados Mensuráveis

- **SC-001**: Com o notch escondido no topo, o Rodrigo acha o traço em até 2 segundos em 10 de 10 tentativas, sobre um fundo escuro e sobre um fundo branco.
- **SC-002**: O Rodrigo reconhece o Fade como transição (não como troca seca) em 10 de 10 aparições.
- **SC-003**: Com o notch escondido, cliques a partir de 9 px da borda, e fora da largura do traço, chegam ao app de baixo em 100% dos testes.
- **SC-004**: Com um atalho gravado, o notch aparece em até 300 ms depois de apertar o atalho, em 20 de 20 tentativas, com qualquer app em foco.
- **SC-005**: Em 100% das reaberturas e atualizações testadas, o atalho e o efeito voltam como foram deixados; quando o atalho não pôde ser registrado, o aviso aparece nas Configurações.
- **SC-006**: Com Zoom ou Desfoque, o percentual fica nítido e no lugar em 100% das aparições gravadas em vídeo, no topo e na base.
- **SC-007**: Com o notch parado, a memória em repouso fica abaixo de 50 MB e a CPU abaixo de 1%.

## Premissas

- Os valores padrão novos (espessura, cor da borda, 50% de largura, duração do Fade) são propostas para o Rodrigo ajustar no teste; todos vêm do tema e podem mudar sem mexer na spec.
- O limite de espessura sobe dos 5 px físicos da spec 004 para 8 px, por isso o SC-003 passa de 6 px para 9 px.
- "Esconder" pelo atalho volta ao estado de repouso do modo atual; no modo sempre visível com o notch à mostra, o atalho o esconde como o "Mostrar notch" da bandeja.
- A memória já foi medida e aprovada (28/12/2026); esta spec só não pode piorá-la.

## Fora de Escopo

- Efeito dissolução (fim do plano de personalização).
- Bordas laterais e notch na vertical (depois das formas).
- Formas, ícones e fontes (specs seguintes).
- Mais de um atalho, ou atalhos para outras ações (abrir Configurações, trocar de IA).
- Assinatura do instalador e provedores novos.
