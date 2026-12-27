# Especificação da Feature: Notch base com modelo de tema

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-26

**Status**: Rascunho revisado (esclarecimentos de 26/12/2026 incorporados)

**Entrada**: descrição do usuário: "Spec 002 do AI Notch: o notch base. Uma pílula sempre visível na tela, que o usuário pode arrastar para qualquer lugar (a posição fica salva) e cujo tamanho ele pode aumentar ou diminuir. Toda a aparência vem de um modelo de tema (princípio VII), com um único tema padrão nesta feature. Fora de escopo: conteúdo de consumo das IAs, card de detalhes, outras formas, efeitos de entrada e saída, modos de visibilidade (hover e atalho), tela de aparência. Meta extra: memória abaixo de 50 MB com o notch aberto. Ver docs/personalizacao.md (P02, P05, P06)."

## Contexto

A spec 001 entregou um app que só existe como ícone na bandeja, com instalação e atualização automática validadas. Esta feature coloca o notch na tela pela primeira vez. Ela é pequena de propósito no que o usuário vê (uma pílula, sem dados de consumo), mas grande no que fica por baixo: o modelo de tema que todas as personalizações futuras (formas, efeitos, ícones, fontes, opacidade) vão usar. Pelo princípio VII, nenhum valor visual do notch pode ficar fixo no código; o tema padrão é carregado pelo mesmo caminho que qualquer tema futuro.

É também a primeira feature com interface visual, e isso muda o consumo de memória do app: os 4,7 MB medidos na spec 001 eram só do ícone na bandeja. Manter o app leve com o notch aberto é um critério desta spec, e não uma esperança.

## Esclarecimentos

### Sessão 2026-12-26

- P: Qual gesto redimensiona o notch? → R: Arrastando a borda da pílula.
- P: Iniciar com o Windows entra nesta spec? → R: Sim, ligado por padrão; o usuário pode desligar depois.

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Ver o notch na tela (Prioridade: P1)

Ao abrir o AI Notch, o usuário vê uma pílula discreta no centro da borda superior da tela principal. Ela fica sempre por cima das outras janelas, não aparece na barra de tarefas e não rouba o foco do que ele está fazendo. Pelo menu da bandeja, ele pode esconder e mostrar o notch.

**Por que esta prioridade**: é a primeira vez que o produto aparece na tela. Sem isso, nenhuma das próximas specs (consumo, card de detalhes, personalização) tem onde morar.

**Teste independente**: instalar a versão desta feature, abrir o app e confirmar a pílula no topo central da tela principal, por cima de um navegador maximizado, sem ícone na barra de tarefas; esconder e mostrar pelo menu da bandeja.

**Cenários de aceitação**:

1. **Dado** o app instalado pela primeira vez, **Quando** o usuário o abre, **Então** a pílula aparece centralizada na borda superior da tela principal, com a aparência do tema padrão.
2. **Dado** o notch visível, **Quando** o usuário maximiza outra janela ou clica nela, **Então** o notch continua visível por cima e o foco fica na janela em que ele clicou.
3. **Dado** o notch visível, **Quando** o usuário olha a barra de tarefas e o Alt+Tab, **Então** o AI Notch não aparece em nenhum dos dois.
4. **Dado** o notch visível, **Quando** o usuário desmarca "Mostrar o notch na tela" na tela de Configurações, **Então** a pílula some; marcando de novo, ela volta no mesmo lugar.
5. **Dado** o notch escondido, **Quando** o usuário abre o atalho do AI Notch de novo (o app já está rodando), **Então** o notch volta a aparecer, sem abrir uma segunda instância.
6. **Dado** o notch visível, **Quando** o usuário clica numa área da tela ao lado da pílula (fora do desenho dela), **Então** o clique chega normalmente ao aplicativo que está embaixo.

---

### História de Usuário 2 - Arrastar o notch e encontrá-lo no mesmo lugar (Prioridade: P1)

O usuário arrasta a pílula para qualquer ponto de qualquer monitor. Quando fecha e abre o app, reinicia o computador ou recebe uma atualização, o notch reaparece exatamente onde ele deixou.

**Por que esta prioridade**: o lugar ideal do notch depende da tela e do jeito de trabalhar de cada pessoa. Um notch que volta sempre para o mesmo ponto fixo vira incômodo no primeiro dia de uso. É o requisito P06 do levantamento.

**Teste independente**: arrastar a pílula para o canto inferior direito do segundo monitor, sair do app, abrir de novo e confirmar que ela está no mesmo ponto; repetir depois de uma atualização de versão.

**Cenários de aceitação**:

1. **Dado** o notch visível, **Quando** o usuário segura a pílula com o botão esquerdo e arrasta, **Então** ela acompanha o cursor e fica onde ele soltar.
2. **Dado** que o usuário arrastou o notch, **Quando** ele sai do app e abre de novo, **Então** o notch aparece na mesma posição e no mesmo monitor.
3. **Dado** o notch numa posição personalizada, **Quando** o app é atualizado para uma versão nova, **Então** a posição continua a mesma depois da atualização.
4. **Dado** o notch salvo num segundo monitor, **Quando** o app abre com esse monitor desconectado, **Então** o notch aparece na posição padrão da tela principal, sem ficar perdido fora da área visível.
5. **Dado** o notch arrastado até a borda da tela, **Quando** o usuário solta a pílula com parte dela para fora, **Então** ela é trazida de volta para ficar inteira dentro da área visível do monitor.
6. **Dado** monitores com escalas diferentes no Windows (por exemplo, 100% e 150%), **Quando** o usuário arrasta o notch de um para o outro, **Então** ele mantém o mesmo tamanho visual relativo ao tema e não fica borrado.

---

### História de Usuário 3 - Ajustar o tamanho do notch (Prioridade: P2)

Com o notch visível, o usuário aumenta ou diminui o tamanho da pílula. O tamanho escolhido fica salvo como a posição.

**Por que esta prioridade**: telas e distâncias de leitura variam muito, e o percentual de consumo (que chega na spec 003) precisa ser legível para cada pessoa. É o requisito P05 do levantamento. Fica em P2 porque o notch já é útil no tamanho padrão.

**Teste independente**: arrastar a borda para aumentar o notch até o máximo e para diminuir até o mínimo, voltar ao padrão pelo menu, sair e abrir o app, e confirmar que o último tamanho foi mantido.

**Cenários de aceitação**:

1. **Dado** o notch visível, **Quando** o usuário passa o mouse na borda da pílula, **Então** o cursor muda para o de redimensionar; **Quando** ele arrasta a borda para fora ou para dentro, **Então** o notch aumenta ou diminui mantendo a proporção do tema e o centro no mesmo lugar.
2. **Dado** o usuário segurando a pílula pelo meio (fora da borda), **Quando** ele arrasta, **Então** o notch se move em vez de mudar de tamanho (História 2).
3. **Dado** a tela de Configurações, **Quando** o usuário usa `+`, `−` ou "Tamanho padrão", **Então** o notch muda de tamanho da mesma forma, sem precisar do mouse sobre a pílula.
4. **Dado** o notch no tamanho mínimo (50% do padrão) ou máximo (200%), **Quando** o usuário tenta passar do limite, **Então** a pílula para de crescer ou diminuir.
5. **Dado** um tamanho escolhido, **Quando** o usuário sai e abre o app, ou o app é atualizado, **Então** o notch volta com o mesmo tamanho.
6. **Dado** um tamanho que faria a pílula sair da tela na posição atual, **Quando** o usuário aumenta o notch, **Então** ele é reposicionado para continuar inteiro dentro da área visível.

---

### História de Usuário 4 - A aparência vem de um tema (Prioridade: P2)

Tudo o que define a aparência do notch (forma, medidas, cores, cantos, sombra, fonte e opacidade) vem de um tema, e não do código. Nesta feature existe um único tema, o padrão, mas ele é carregado pelo mesmo caminho que os temas futuros. Quem quiser testar pode copiar o tema padrão para a pasta de dados do app, mudar uma cor e ver a mudança ao reabrir o app.

**Por que esta prioridade**: é a base do diferencial do produto (princípio VII). Se o notch nascer com valores fixos no código, cada personalização futura vira uma reforma. Fica em P2, e não em P1, porque o usuário final ainda não troca de tema nesta feature; o valor aparece nas specs 004 a 006.

**Teste independente**: copiar o tema padrão para a pasta de temas do usuário, mudar a cor de fundo, reabrir o app e ver a pílula com a cor nova; depois corromper o arquivo e confirmar que o app abre com o tema padrão e avisa o problema.

**Cenários de aceitação**:

1. **Dado** o app recém-instalado, **Quando** ele abre, **Então** a pílula usa o tema padrão, que vem junto com o app.
2. **Dado** um tema do usuário válido na pasta de dados do app e marcado como ativo, **Quando** o app abre, **Então** a pílula usa as cores, medidas e cantos desse tema.
3. **Dado** um tema do usuário com erro (arquivo ilegível, campo obrigatório faltando ou valor fora do permitido), **Quando** o app abre, **Então** o notch usa o tema padrão e a tela de Configurações mostra um aviso informativo "Tema com erro ({motivo}): usando o padrão.", sem fechar o app.
4. **Dado** um tema do usuário que deixa o texto do notch com contraste abaixo do mínimo de acessibilidade, **Quando** o app carrega esse tema, **Então** o tema é aplicado e a tela de Configurações mostra o aviso informativo "Tema com contraste baixo: o texto pode ficar ilegível" (princípio VII).
5. **Dado** uma atualização do app que muda o tema padrão, **Quando** o usuário tem um tema próprio ativo, **Então** o tema dele continua sendo usado e não é sobrescrito.

---

### História de Usuário 5 - Abrir junto com o Windows (Prioridade: P2)

Depois de instalado, o AI Notch abre sozinho sempre que o usuário entra no Windows, sem precisar procurar o atalho. Quem não quiser desliga a opção.

**Por que esta prioridade**: o notch só tem valor se estiver na tela o tempo todo, e o teste de uso no dia a dia (SC-007) depende disso. Decisão do Rodrigo em 26/12/2026: ligado por padrão, com opção de desligar.

**Teste independente**: instalar, reiniciar o Windows e ver o notch aparecer sozinho; desmarcar a opção na tela de Configurações, reiniciar e confirmar que o app não abre.

**Cenários de aceitação**:

1. **Dado** o app recém-instalado, **Quando** o usuário reinicia o computador e entra no Windows, **Então** o AI Notch abre sozinho, com o notch na posição salva.
2. **Dado** a tela de Configurações, **Quando** o usuário desmarca "Iniciar com o Windows", **Então** o app deixa de abrir sozinho no próximo login; marcando de novo, volta a abrir.
3. **Dado** que o usuário desligou a opção, **Quando** o app é atualizado, **Então** a opção continua desligada.
4. **Dado** que o usuário ligou ou desligou a opção pelas Configurações do Windows (Aplicativos de inicialização), **Quando** ele abre a tela de Configurações (ou volta para ela), **Então** a caixa reflete o estado real.
5. **Dado** o app desinstalado, **Quando** o usuário entra no Windows, **Então** nada do AI Notch tenta abrir.

---

### Casos de Borda

- **Tela cheia:** nesta feature, o notch fica por cima também de jogos e apresentações em tela cheia. A opção de esconder em tela cheia fica para a spec 004 (visibilidade). O usuário pode esconder pelo menu da bandeja.
- **Resolução ou escala mudada com o app aberto:** o notch continua inteiro dentro da área visível e com o tamanho visual correto.
- **Arquivo de preferências corrompido:** o app abre com posição, tamanho e visibilidade padrão, e regrava o arquivo; não fecha nem mostra erro técnico.
- **Arrastar muito rápido ou soltar fora de qualquer monitor:** a posição final é sempre ajustada para dentro do monitor mais próximo.
- **Clique simples (sem arrastar) na pílula:** não faz nada nesta feature (o card de detalhes chega na spec 003), e não deve ser confundido com início de arraste.
- **Barra de tarefas no topo da tela:** a posição padrão desconta a barra de tarefas para a pílula não ficar escondida atrás dela.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: O app DEVE mostrar o notch ao abrir, em forma de pílula, na posição salva ou, na primeira vez, centralizado na borda superior da área útil da tela principal.
- **FR-002**: O notch DEVE ficar sempre por cima das outras janelas, sem aparecer na barra de tarefas nem no Alt+Tab, e sem tirar o foco de outra janela quando aparece.
- **FR-003**: Fora do desenho da pílula, os cliques DEVEM passar para o aplicativo que estiver embaixo.
- **FR-004**: O menu da bandeja DEVE ter o item "Esconder notch"/"Mostrar notch", e a visibilidade escolhida DEVE ser salva.
- **FR-005**: Abrir o atalho com o app já rodando DEVE mostrar o notch (se estiver escondido), sem criar uma segunda instância.
- **FR-006**: O usuário DEVE conseguir arrastar o notch com o botão esquerdo para qualquer ponto de qualquer monitor conectado.
- **FR-007**: Ao soltar, a posição DEVE ser ajustada para a pílula ficar inteira dentro da área visível do monitor mais próximo, e então salva.
- **FR-008**: A posição DEVE ser salva de um jeito que sobreviva a sair do app, reiniciar o computador e atualizar o app, e que identifique o monitor.
- **FR-009**: Se o monitor salvo não estiver disponível, o notch DEVE abrir na posição padrão da tela principal.
- **FR-010**: O usuário DEVE conseguir aumentar e diminuir o notch arrastando a borda da pílula (mantendo a proporção do tema) e pelo menu da bandeja ("Tamanho" → "Aumentar", "Diminuir", "Tamanho padrão", em passos de 10%), sempre entre 50% e 200% do tamanho do tema. Arrastar pelo meio da pílula move; arrastar pela borda redimensiona.
- **FR-011**: O tamanho escolhido DEVE ser salvo junto com a posição e mantido após sair, reiniciar e atualizar.
- **FR-012**: Nenhum valor visual do notch (forma, largura, altura, raio dos cantos, cores, borda, sombra, fonte, opacidade) PODE ficar fixo no código: todos DEVEM vir do tema ativo.
- **FR-013**: O app DEVE trazer um tema padrão embutido e carregá-lo pelo mesmo caminho de validação que um tema do usuário.
- **FR-014**: O app DEVE aceitar um tema do usuário na pasta de dados do app, validá-lo ao abrir e, se ele for inválido, usar o tema padrão e mostrar no menu da bandeja o aviso informativo "Tema com erro: usando o padrão".
- **FR-015**: O app DEVE calcular o contraste entre o texto e o fundo do tema ativo e avisar no menu da bandeja quando ficar abaixo do mínimo de acessibilidade (4,5:1).
- **FR-016**: Uma atualização do app NUNCA PODE sobrescrever temas ou preferências do usuário.
- **FR-017**: O notch DEVE respeitar a escala de exibição de cada monitor, sem ficar borrado nem mudar de tamanho visual ao passar de um monitor para outro.
- **FR-018**: Nesta feature, a pílula mostra apenas a identidade do app (nome "AI Notch" e, se o tema pedir, o ícone do app), sem dados de consumo.
- **FR-019**: O app DEVE se registrar para abrir no login do usuário do Windows na primeira execução depois de instalado, sem pedir administrador, e o menu da bandeja DEVE ter o item marcável "Iniciar com o Windows", que liga e desliga esse registro e mostra o estado real.
- **FR-020**: A escolha do usuário sobre iniciar com o Windows DEVE sobreviver a atualizações, e a desinstalação DEVE remover o registro.
- **FR-021** *(26/12/2026, depois do teste do cenário C)*: O menu da bandeja DEVE ter só três itens: a versão (informativa), "Configurações" e "Sair". Mostrar ou esconder o notch (FR-004), o tamanho (FR-010), iniciar com o Windows (FR-019), os avisos de tema (FR-014, FR-015) e o aviso de atualização passam para a tela de Configurações. Onde FR-004, FR-010, FR-014, FR-015 e FR-019 dizem "menu da bandeja", vale a tela de Configurações.
- **FR-022** *(26/12/2026)*: "Configurações" DEVE abrir uma janela própria com: mostrar ou esconder o notch; tamanho (aumentar, diminuir, padrão, com o percentual atual); iniciar com o Windows; avisos de tema, quando houver; e a versão instalada, com o botão de atualizar quando houver versão nova. A janela é criada ao abrir e destruída ao fechar, para não pesar na memória do notch parado (SC-001). Uma segunda abertura traz a janela existente para a frente.
- **FR-023** *(26/12/2026)*: O redimensionar pela borda DEVE funcionar só pelas laterais e pelos cantos da pílula. O meio das bordas de cima e de baixo não mostra o cursor de redimensionar e, como o meio da pílula, arrasta.
- **FR-024** *(26/12/2026)*: Quando houver versão nova, o app DEVE avisar por notificação do Windows (como na spec 001) e pela tela de Configurações, já que o item de atualizar sai do menu.

### Entidades Principais

- **Tema**: conjunto nomeado de valores de aparência do notch: identificador, nome, versão do formato, forma (nesta feature, só "pílula"), largura e altura base, raio dos cantos, cor de fundo, cor do texto, cor e espessura da borda, sombra, família e tamanho da fonte, opacidade em repouso. O tema padrão vem com o app; temas do usuário ficam na pasta de dados do app.
- **Preferências do notch**: o que o usuário escolheu e precisa sobreviver a reinícios e atualizações: tema ativo, visível ou escondido, escala (50% a 200%), monitor, posição e iniciar com o Windows.

## Critérios de Sucesso *(obrigatório)*

### Resultados Mensuráveis

- **SC-001**: Com o notch visível e parado, o app inteiro (incluindo os processos da interface) usa menos de 50 MB na coluna "Memória" da aba Processos do Gerenciador de Tarefas do Windows, somando o grupo "AI Notch".
- **SC-002**: Com o notch visível e parado, o app usa menos de 1% de CPU em média ao longo de 1 minuto.
- **SC-003**: O notch aparece na tela em menos de 2 segundos depois de o usuário abrir o app.
- **SC-004**: Em 100% das reaberturas, reinícios e atualizações testados, o notch volta na posição e no tamanho salvos (ou na posição padrão, se o monitor salvo não existir).
- **SC-005**: Arrastar o notch acompanha o cursor sem atraso perceptível (sem "pulos" visíveis num monitor de 60 Hz).
- **SC-006**: Uma mudança de cor feita num tema do usuário aparece no notch ao reabrir o app, sem mudar nenhuma linha de código.
- **SC-007**: ~~O Rodrigo usa o notch no dia a dia por pelo menos 3 dias antes de a spec 003 começar, e registra o que incomodou.~~ Dispensado em 26/12/2026: o Rodrigo já usa a ferramenta de referência há tempo e sabe o que quer.

## Premissas

- O tema é um arquivo de texto legível (formato a definir no plano), editável à mão nesta feature; a tela de aparência para trocar de tema sem editar arquivos é da spec 004.
- A posição padrão é o centro da borda superior da área útil da tela principal (descontando a barra de tarefas se ela estiver no topo).
- Redimensionar é arrastando a borda da pílula (decisão do Rodrigo em 26/12/2026), pelas pontas (laterais e cantos), com os botões da tela de Configurações como alternativa sem mouse.
- Decisão de 26/12/2026 (FR-021, FR-022): as opções (mostrar o notch, tamanho, iniciar com o Windows) e os avisos ficam numa tela de Configurações simples; o menu da bandeja tem só versão, "Configurações" e "Sair". A tela de aparência (spec 004) amplia essa tela.
- O consumo de memória medido inclui todos os processos do app que o Gerenciador de Tarefas agrupa sob "AI Notch".

## Fora de Escopo

- Lugar definitivo dos avisos e erros (tema inválido, contraste baixo): decisão de 26/12/2026 de tirar do menu da bandeja, porque o Rodrigo não encontrou o aviso no teste. O novo lugar, decidido em 26/12/2026, é a tela de Configurações (FR-022); um lugar mais visível (por exemplo, no próprio notch) fica para uma spec futura.
- Escolha de tema por tela: nesta feature o tema ativo é trocado editando `preferences.json`. O teste mostrou que editar JSON à mão é frágil (extensão `.txt` escondida pelo Windows), então a escolha por tela é obrigatória antes do lançamento.

- Dados de consumo das IAs e o card de detalhes no hover (spec 003).
- Modos de visibilidade por área de hover e por atalho de teclado, efeitos de entrada e saída, opacidade configurável pela interface e esconder em tela cheia (spec 004).
- Outras formas além da pílula (spec 005).
- Ícones e fontes personalizados e importação de arquivos (spec 006).
- Tela de aparência para escolher ou editar temas pela interface (spec 004).
