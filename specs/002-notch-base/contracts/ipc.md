# Contrato: comandos e eventos entre o frontend e o Rust

A janela do notch só pode chamar estes comandos (permissões em `src-tauri/capabilities/`).

## Comandos

| Comando | Entrada | Saída | Efeito |
|---|---|---|---|
| `get_notch_state` | — | `{ theme: Theme, scale: number, windowSize: {width,height}, pill: {x,y,width,height}, margin: number }` (px lógicos) | Tema ativo já validado, escala e o tamanho calculado pelo Rust, que o CSS usa sem recalcular |
| `set_scale` | `{ scale: number, commit: boolean }` | `{ scale: number }` | Limita a 0,5–2,0 e redimensiona a janela mantendo o centro. Com `commit: true`, ajusta para dentro da tela e salva; com `false`, só redimensiona (durante o arraste da borda) |

O fim do arraste da posição não é um comando: o Rust trata `WindowEvent::Moved` com 300 ms de espera, ajusta para dentro do monitor e salva (FR-007, FR-008). `WindowEvent::ScaleFactorChanged` recalcula o tamanho e emite `notch://state-changed`.

## Eventos (Rust → frontend)

| Evento | Carga | Quando |
|---|---|---|
| `notch://state-changed` | mesmo formato de `get_notch_state` | Escala mudou pelo menu ou a escala de exibição do monitor mudou |

## Do frontend, além dos comandos

- `getCurrentWindow().startDragging()` ao arrastar pelo meio da pílula (permissão `core:window:allow-start-dragging`).
