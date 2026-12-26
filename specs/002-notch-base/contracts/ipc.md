# Contrato: comandos e eventos entre o frontend e o Rust

A janela do notch só pode chamar estes comandos (permissões em `src-tauri/capabilities/`).

## Comandos

| Comando | Entrada | Saída | Efeito |
|---|---|---|---|
| `get_notch_state` | — | `{ theme: Theme, scale: number }` | Tema ativo já validado e escala atual |
| `set_scale` | `{ scale: number }` | `{ scale: number }` | Limita a 0,5–2,0, redimensiona a janela mantendo o centro, ajusta para dentro da tela e salva |
| `drag_finished` | — | — | Ajusta a posição para dentro do monitor mais próximo e salva (FR-007, FR-008) |

## Eventos (Rust → frontend)

| Evento | Carga | Quando |
|---|---|---|
| `notch://state-changed` | `{ theme, scale }` | Escala mudou pelo menu da bandeja |

## Do frontend, além dos comandos

- `getCurrentWindow().startDragging()` ao arrastar pelo meio da pílula (permissão `core:window:allow-start-dragging`).
