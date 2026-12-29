# Especificação da Feature: Ajustes das Configurações e IA não conectada

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-29

**Status**: Rascunho

**Entrada**: descrição do usuário: "Ao clicar em salvar nas configurações, não sair da tela. Apenas inabilitar o botão salvar novamente. Gravar Atalho deve ser no modo de seleção de atalho na tela e não digitando no teclado. Se o atalho já estiver em uso, sistema avisa e não permite salvar. Criar os campos de seleção e mostra do atalho. Na seção de Provedores das configurações, utilizar o ícone original da IA e o nome na frente. Abaixo do nome e de forma discreta, informar a última leitura em fonte pequena. Na frente do nome e ícone, mais ao canto direito da tela, utilizar um outro ícone para mostrar se está conectado ou não. Quando um provedor não estiver conectado, ao invés de colocarmos a mensagem 'Claude não conectado', vamos apenas mostrar um ponto de exclamação vermelho por alguns minutos e depois ele deverá sumir, mantendo apenas o que estiver conectado." (Rodrigo, 28/12/2026)

## Contexto

Pedidos do Rodrigo depois de validar a versão 0.10.0, registrados em [docs/backlog-proximos.md](../../docs/backlog-proximos.md). Mexe na tela de Configurações (spec 008), no atalho (spec 004b) e no que o notch mostra para uma IA sem login (specs 003 e 005).

**Decidido com o Rodrigo**:
- Salvar não fecha a tela; o botão fica desabilitado até a próxima mudança (28/12/2026).
- O atalho é montado por campos de seleção, com a prévia do atalho; atalho em uso avisa e não deixa salvar (28/12/2026).
- Provedores: ícone oficial e nome; última leitura abaixo, em letra pequena; ícone de conectado ou não no canto direito (28/12/2026).
- IA nunca conectada: "!" vermelho por 3 minutos e depois some do notch. Login vencido mantém o "!" até o usuário entrar de novo. Nenhuma IA conectada: o notch fica só com "AI Notch". O tempo vem do tema (29/12/2026, card de decisão).

**Proposta (o Rodrigo valida no teste)**:
- O "!" some a no máximo 30 s depois dos 3 minutos (é o ritmo do laço dos provedores).
- A regra vale para todas as IAs, inclusive o Codex: hoje o Codex sem login nem aparece; passa a mostrar o "!" por 3 minutos e depois some, como o Claude.
- Depois de Salvar, a tela mostra "Alterações salvas" por alguns segundos.
- Ícone de estado nos Provedores: verde com visto para conectado, vermelho com X para não conectado ou login vencido, e cinza com relógio enquanto a primeira leitura não terminou.
- Teclas oferecidas no atalho: as mesmas aceitas hoje (A a Z, 0 a 9, F1 a F24 menos F12).

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Salvar sem fechar (Prioridade: P1)

O usuário muda uma preferência, clica em Salvar e continua na tela, com o Salvar desabilitado.

**Teste independente**: mudar a forma, clicar em Salvar, conferir que a tela segue aberta e que Cancelar depois não desfaz o que foi salvo.

**Cenários de aceitação**:

1. **Dado** uma mudança na tela, **Quando** o usuário clica em Salvar, **Então** a tela continua aberta, o Salvar fica desabilitado e aparece "Alterações salvas".
2. **Dado** a tela depois de Salvar, **Quando** o usuário muda outra coisa, **Então** o Salvar volta a ficar habilitado.
3. **Dado** a tela depois de Salvar, **Quando** o usuário clica em Cancelar, no X ou aperta Esc, **Então** só o que mudou depois do Salvar é desfeito, e a tela fecha.

### História de Usuário 2 - Atalho por seleção (Prioridade: P1)

O usuário monta o atalho escolhendo as teclas em campos da tela, vê a prévia e só salva um atalho que funciona.

**Teste independente**: escolher Ctrl, Alt e N, conferir a prévia "Ctrl + Alt + N" e que o atalho passa a valer; escolher uma combinação em uso por outro app e conferir o aviso e o Salvar desabilitado.

**Cenários de aceitação**:

1. **Dado** a seção Geral, **Quando** o usuário olha o atalho, **Então** vê caixas para Ctrl, Alt, Shift e Win, uma lista de teclas e a prévia do atalho.
2. **Dado** uma combinação válida e livre, **Quando** o usuário termina de escolher, **Então** a prévia mostra o atalho e ele passa a mostrar e esconder o notch.
3. **Dado** uma combinação em uso por outro app, **Quando** o usuário escolhe, **Então** a tela avisa que ela está em uso, o atalho anterior continua valendo e o Salvar fica desabilitado até escolher outra ou voltar à anterior.
4. **Dado** uma combinação fora das regras (sem modificador, ou a do AltGr), **Quando** o usuário escolhe, **Então** a tela diz o motivo e o Salvar fica desabilitado.
5. **Dado** um atalho salvo, **Quando** o usuário escolhe "Nenhuma" na lista de teclas, **Então** o atalho é removido.
6. **Dado** o teclado, **Quando** o usuário navega pelos campos, **Então** todos são alcançáveis por Tab e têm nome para o leitor de tela.

### História de Usuário 3 - Provedores com ícone e estado (Prioridade: P2)

Na seção Provedores, cada IA aparece com o ícone oficial, o nome, a última leitura em letra pequena e um ícone de conectado ou não à direita.

**Cenários de aceitação**:

1. **Dado** a seção Provedores, **Quando** ela abre, **Então** cada IA tem o ícone oficial, o nome e, abaixo, a última leitura em letra pequena.
2. **Dado** uma IA conectada, **Quando** a linha aparece, **Então** o canto direito mostra o ícone de conectado.
3. **Dado** uma IA sem login ou com login vencido, **Quando** a linha aparece, **Então** o canto direito mostra o ícone de não conectado.
4. **Dado** o leitor de tela, **Quando** ele lê a linha, **Então** diz o nome, o estado e a última leitura (o ícone de estado tem nome acessível).

### História de Usuário 4 - IA não conectada vira "!" e some (Prioridade: P2)

Uma IA sem login aparece no notch só como um "!" vermelho por 3 minutos e depois some, deixando só as IAs conectadas.

**Teste independente**: com o Claude sem login, abrir o app, conferir o "!" vermelho, esperar o tempo do tema e conferir que ele some e que a forma encolhe.

**Cenários de aceitação**:

1. **Dado** uma IA sem login, **Quando** o notch aparece, **Então** ela mostra só um "!" vermelho, sem o texto "não conectado", em qualquer forma.
2. **Dado** o "!" à mostra, **Quando** passam 3 minutos (o tempo do tema), **Então** a IA some do notch e a forma passa a ter o tamanho das IAs que sobraram.
3. **Dado** uma IA com o login vencido, **Quando** passam os 3 minutos, **Então** o "!" continua, até o usuário entrar de novo.
4. **Dado** nenhuma IA conectada, **Quando** todas somem, **Então** o notch mostra só "AI Notch".
5. **Dado** uma IA escondida, **Quando** o usuário entra nela, **Então** ela volta ao notch na próxima leitura.
6. **Dado** o leitor de tela, **Quando** ele lê o "!", **Então** diz "Claude: não conectado".

## Casos de Borda

- O app abre com a IA já sem login: os 3 minutos contam a partir da primeira tentativa desta execução.
- A IA cai para "sem login" com o app aberto (o usuário saiu da conta): os 3 minutos contam a partir dali.
- O app reabre: o "!" aparece de novo por 3 minutos (o tempo não é guardado).
- Tema com o tempo zero: a IA sem login nem aparece.
- Tema antigo sem o campo: valem 3 minutos.
- O Rust e a tela contam as mesmas IAs: a decisão de esconder vem do Rust, no retrato do provedor, para o tamanho da janela e o desenho não divergirem.
- Atalho: a combinação escolhida é a mesma salva; nada acontece.
- Atalho: Cancelar depois de trocar o atalho volta o anterior, como hoje.
- Salvar com o atalho em uso por outro app: desabilitado.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: Salvar NÃO DEVE fechar a tela; DEVE tornar o estado atual a nova referência do Cancelar e desabilitar o Salvar até a próxima mudança.
- **FR-002**: Depois de Salvar, a tela DEVE confirmar com "Alterações salvas", anunciado ao leitor de tela.
- **FR-003**: O atalho DEVE ser montado por campos de seleção (Ctrl, Alt, Shift, Win e a tecla), sem gravar teclas apertadas.
- **FR-004**: A tela DEVE mostrar a prévia do atalho escolhido.
- **FR-005**: Uma combinação em uso por outro app ou fora das regras DEVE gerar aviso e desabilitar o Salvar; o atalho anterior continua valendo.
- **FR-006**: Escolher "Nenhuma" na tecla DEVE remover o atalho.
- **FR-007**: Cada IA na seção Provedores DEVE ter o ícone oficial, o nome, a última leitura em letra pequena abaixo do nome e um ícone de estado à direita, com nome acessível.
- **FR-008**: No notch, uma IA sem login DEVE aparecer só como um "!" vermelho, com o nome acessível "<IA>: não conectado".
- **FR-009**: Uma IA sem login DEVE sumir do notch depois do tempo do tema (padrão de 3 minutos), contado da primeira tentativa sem login desta execução.
- **FR-010**: Uma IA com o login vencido NÃO DEVE sumir.
- **FR-011**: A IA escondida NÃO DEVE contar para o tamanho da forma nem para o "+N"; o Rust e a tela DEVEM usar a mesma decisão.
- **FR-012**: O tempo DEVE vir do tema (princípio VII), entre 0 e 3600 segundos.
- **FR-013**: A versão do app DEVE passar para 0.11.0.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: Salvar nunca fecha a tela (teste).
- **SC-002**: Nenhum atalho que o Windows recuse por estar em uso pode ser salvo (teste). Limite: o Windows só recusa atalhos globais de outros apps; um atalho interno de um app (por exemplo, do navegador) não é detectado.
- **SC-003**: Uma IA sem login some do notch entre 3 min e 3 min 30 s depois de aparecer (teste com relógio simulado e validação do Rodrigo).

## Premissas

- "Sem login" é o estado `notConnected` de hoje; "login vencido" é o `needsAuth`. "Não instalado" e "sem medição" não mudam.
- Os comandos do Rust para o atalho continuam os mesmos; só a tela muda. Pausar e religar o atalho (usados na gravação por teclado) ficam sem uso e saem na spec do novo atalho (P03).
- Uma IA que nunca conseguiu ler (falha sem leitura anterior) aparece nos Provedores como "Sem dados", não como conectada (princípio III).

## Fora de Escopo

- Mudar o que o atalho faz (o P03 continua com spec própria).
- Provedores Copilot e Grok.
- Guardar o tempo do "!" entre execuções.
