# Pesquisa: Notch base com modelo de tema

Decisões técnicas da spec 002. Cada uma tem decisão, motivo e alternativas consideradas.

## R1. Janela do notch

- **Decisão**: uma única janela do Tauri, criada no `setup`, sem moldura (`decorations: false`), transparente, sempre por cima (`always_on_top`), fora da barra de tarefas (`skip_taskbar`), sem sombra do sistema (`shadow: false`), não focável e sem redimensionamento nativo (`resizable: false`). O tamanho da janela é o retângulo da pílula mais uma margem de 6 px (escalada) para a alça de redimensionar.
- **Motivo**: atende FR-001 a FR-003 com o mínimo de peças. Com a janela do tamanho da pílula, os cliques fora dela já caem no app de baixo sem nenhuma lógica extra (FR-003). Sobra só a margem de 6 px e os cantos arredondados, que ainda capturam clique; isso fica registrado como limitação aceita.
- **Alternativas**: janela do tamanho da tela com `set_ignore_cursor_events` alternado por teste de posição do cursor. Rejeitada porque exige ler o cursor o tempo todo (custo de CPU, contra o princípio IV) e há relatos de que o click-through em janelas transparentes falha em alguns cenários do Windows ([tauri#11461](https://github.com/tauri-apps/tauri/issues/11461)). Plugins de terceiros com polígonos de clique (`tauri-plugin-polygon`, `tauri-plugin-penetrable`) também foram rejeitados: são dependências pouco usadas para um problema que o tamanho da janela já resolve.

## R2. Arrastar e redimensionar

- **Decisão**: o frontend trata os eventos de ponteiro. Ao apertar o botão no meio da pílula, chama `startDragging()` da janela (arraste nativo, suave). Na margem de 6 px, o frontend calcula a nova escala pela distância do cursor ao centro e chama o comando `set_scale`. A escala é limitada a 0,5–2,0 e a proporção do tema é mantida. O Rust redimensiona a janela mantendo o centro e aplica a regra de "ficar inteiro na tela". Um clique sem movimento de mais de 4 px não conta como arraste.
- **Motivo**: o redimensionamento nativo do Windows não mantém proporção e mudaria largura e altura de forma independente. Arrastar pelo meio com `startDragging()` é o caminho oficial e não precisa de cálculo próprio de posição.
- **Alternativas**: `start_resize_dragging` nativo (não mantém proporção); roda do mouse com Ctrl (descartado pelo Rodrigo em 26/12).

## R3. Preferências e posição salvas

- **Decisão**: arquivo `preferences.json` na pasta de configuração do app (`app_config_dir`, em `%APPDATA%\com.rodrigoseixas.ainotch\`), lido e gravado pelo Rust com `serde_json`. A posição é guardada como o **centro da pílula em coordenadas lógicas, relativo à área útil do monitor**, junto com o nome e o retângulo do monitor. Ao abrir, uma função pura decide a posição final: monitor salvo presente → posição salva ajustada para dentro da área útil; ausente → posição padrão (centro do topo da área útil da tela principal). Gravação atômica (arquivo temporário + renomear), feita ao soltar o arraste, ao mudar a escala e nos itens do menu.
- **Motivo**: guardar o centro relativo ao monitor sobrevive a mudanças de escala de exibição e a monitores reorganizados (FR-008, FR-009, FR-017). A lógica de decisão fica testável sem janela.
- **Alternativas**: `tauri-plugin-window-state`. Rejeitado porque salva o tamanho e a posição da janela, mas não a escala do tema nem a regra de fallback por monitor; teríamos de contornar o plugin em vez de usá-lo.

## R4. Formato e carga do tema

- **Decisão**: tema em JSON com `formatVersion: 1` (ver [contracts/theme-format.md](contracts/theme-format.md)). O tema padrão é embutido no binário (`include_str!`) e passa pela mesma função `parse_and_validate` que os temas do usuário, que ficam em `%APPDATA%\com.rodrigoseixas.ainotch\themes\*.json`. O Rust valida (campos obrigatórios, faixas, cores em `#RRGGBB` ou `#RRGGBBAA`), calcula o contraste WCAG entre `text` e `background` e entrega ao frontend um tema já validado. O frontend só transforma o tema em variáveis CSS; nenhum componente tem cor ou medida fixa.
- **Motivo**: JSON é legível e editável à mão (premissa da spec), e o `serde` já faz a maior parte da validação. Validar no Rust mantém uma única fonte de verdade e permite testar sem navegador. Variáveis CSS deixam o caminho aberto para formas e efeitos futuros (specs 004 e 005).
- **Alternativas**: TOML (menos familiar para quem edita tema de interface); validar no frontend (duplicaria regras e dificultaria testar a regra de fallback).

## R5. Início com o Windows

- **Decisão**: `tauri-plugin-autostart` 2.x (usa a chave `Run` do registro do usuário, sem administrador). Na primeira execução, se a flag `autostartInitialized` das preferências estiver falsa, o app liga o início automático e grava a flag; depois disso, a escolha do usuário manda. O item "Iniciar com o Windows" do menu é marcável e lê `is_enabled()` a cada abertura do menu, para refletir mudanças feitas nas Configurações do Windows. A desinstalação remove a entrada por um hook do instalador NSIS (`installerHooks`, macro `NSIS_HOOK_POSTUNINSTALL`).
- **Motivo**: plugin oficial, só Rust, atende FR-019 e FR-020. A flag evita religar o início automático depois que o usuário desligou (por exemplo, numa atualização).
- **Alternativas**: gravar a chave do registro à mão (reinventa o plugin); atalho na pasta Inicializar (mais difícil de detectar se o usuário removeu).

## R6. Memória abaixo de 50 MB (risco principal)

- **Contexto**: a medição da spec 001 (4,7 MB) não incluía WebView2. Cada janela com WebView2 cria processos de navegador, renderizador e GPU, e a documentação da Microsoft não dá um número base ([WebView2: desempenho](https://learn.microsoft.com/microsoft-edge/webview2/concepts/performance)). Relatos da comunidade com Tauri ficam entre 30 e 80 MB para janelas simples.
- **Decisão**: tratar a memória como gate, medida cedo. A primeira tarefa de implementação é um protótipo mínimo (janela transparente com uma pílula estática, sem React) gerado pelo CI e medido pelo Rodrigo no Gerenciador de Tarefas. Regras desde o início: uma única janela e um único WebView; frontend sem bibliotecas além do React; nenhum timer ou animação em repouso.
- **Se passar de 50 MB**, nesta ordem: (1) pedir ao WebView2 nível de memória baixo quando o notch estiver parado (`MemoryUsageTargetLevel = Low`, via acesso ao controlador do WebView2 no Rust); (2) trocar React por TypeScript puro só na janela do notch; (3) levar ao Rodrigo a decisão de ajustar a meta ou desenhar o notch sem WebView, que seria uma mudança de stack e precisa de spec própria.
- **Motivo**: descobrir o problema no começo custa um protótipo; descobrir no fim custa refazer a interface.

## R7. Testes

- **Decisão**: a lógica fica em funções puras no Rust e é testada com `cargo test`: validação do tema, contraste, decisão de posição e fallback de monitor, limites e passos da escala, decisão de início automático na primeira execução e leitura e gravação das preferências (com arquivo corrompido). No frontend, Vitest com jsdom testa a conversão de tema em variáveis CSS e a regra arrastar × redimensionar × clique. O que depende do Windows real (sempre por cima, foco, Alt+Tab, DPI misto, login) é validado pelo quickstart.
- **Motivo**: segue o padrão da spec 001 (máquina de estados pura, plugin fino) e o princípio V.
