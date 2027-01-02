# Spec 022: Esconder o notch com um app em tela cheia

**Entrada**: issue [#49](https://github.com/rodrigo-seixas/ai-notch/issues/49), da versão 1.1.0. Com um jogo, um vídeo ou uma apresentação em tela cheia, o notch continua por cima.

## Esclarecimentos

### Sessão 2027-01-02 (propostas adotadas, a confirmar na validação)

- A opção vem **ligada**: quem abre um jogo ou apresenta não espera um notch por cima.
- O atalho do notch não faz nada enquanto um app está em tela cheia.

## História

Como usuário que joga, assiste ou apresenta no mesmo computador, quero que o notch saia da frente sozinho e volte depois, sem mexer nas Configurações.

## Requisitos Funcionais

- **FR-001**: Com um app em tela cheia no monitor do notch, o notch DEVE sumir em até 2 segundos, e voltar em até 2 segundos depois que o app sair da tela cheia.
- **FR-002**: Janela maximizada, área de trabalho, Alt+Tab, menu Iniciar e a tela de Configurações do AI Notch NÃO contam como tela cheia. Um app em tela cheia em outro monitor também não.
- **FR-003**: A opção "Esconder com um app em tela cheia" DEVE ficar em Configurações → Geral, ligada por padrão, e ser salva.
- **FR-004**: Esconder pela tela cheia NÃO muda "Mostrar o notch na tela": quem tinha escondido o notch continua sem ele.
- **FR-005**: Com um app em tela cheia, o atalho do notch é ignorado.
- **FR-006**: Com dois monitores, usar o outro monitor NÃO traz o notch de volta sobre o filme. Uma janela comum aberta no mesmo monitor, sim.
- **FR-007**: O app só consulta posição, estilo e tipo da janela em uso: nunca o título nem o conteúdo, e nada vai para log.
- **FR-008**: Ao voltar, o notch DEVE estar na posição e no tamanho salvos, mesmo que o jogo tenha trocado a resolução da tela.

## Limite conhecido

- No Windows com uma janela sem barra de título maximizada num monitor sem barra de tarefas, o app pode tratá-la como tela cheia.

## Critérios de Sucesso

- **SC-001**: A decisão (o que esconde e o que não esconde) tem teste automático para cada caso do FR-002 e do FR-006.
- **SC-002**: O Rodrigo confere no Windows com um vídeo do navegador em tela cheia (F11 ou YouTube), um jogo ou uma apresentação, e uma janela maximizada.

## Plano

`src-tauri/src/fullscreen.rs`: uma volta por segundo, só com a opção ligada e o notch visível. `decide` é pura; `windows::see` lê o estado de uma janela. Não há evento do Windows que avise a entrada em tela cheia de todo tipo de app, por isso a consulta periódica; são poucas chamadas locais por segundo. `NotchRuntime::on_screen` junta a preferência e a tela cheia. Dependência nova: nenhuma (só o recurso `Win32_Graphics_Dwm` do `windows-sys`).
