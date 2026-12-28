# Contrato: atalho de teclado (IPC)

## Comandos da janela de Configurações

| Comando | Entrada | Saída | Erros |
|---|---|---|---|
| `set_shortcut` | `{ shortcut: "Ctrl+Alt+N" }` | `SettingsView` com `appearance.shortcut` novo | `appearance.shortcutError = "invalid"` (fora das regras; o atalho solto pela gravação volta) ou `"refused"` (o sistema recusou; o anterior continua) |
| `clear_shortcut` | — | `SettingsView` com `appearance.shortcut = null` (chama `UnregisterHotKey`) | — |
| `pause_shortcut` | — | nada | Solta o atalho enquanto a tela grava |
| `resume_shortcut` | — | `SettingsView` | Registra de novo o atalho salvo (ao cancelar a gravação) |

O `get_settings` traz `shortcutError: "in_use"` quando o atalho salvo não está registrado (abertura, volta da pausa). Fechar a janela de Configurações no meio da gravação religa o atalho pelo evento `Destroyed` da janela.

Todos precisam de permissão em `capabilities/settings.json` e de registro em `build.rs` e `lib.rs`.

## Evento para a janela do notch

| Evento | Carga | Quando |
|---|---|---|
| `notch://shortcut` | nenhuma | O atalho foi apertado, no modo escondido, com o notch ligado |

Nos outros casos (notch fechado pela bandeja ou modo sempre visível), o Rust alterna `visible` sozinho e emite o `notch://state` que já existe.
