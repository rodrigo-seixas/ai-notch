# Contrato: tela de Configurações (spec 002)

FR-022 e FR-024. Janela própria (`settings`, arquivo `settings.html`), com borda e título "Configurações do AI Notch", 420 × 520, sem redimensionar. É criada ao clicar em "Configurações" no menu e destruída ao fechar, para não ocupar memória enquanto não é usada. Um segundo clique com ela aberta só a traz para a frente.

## Conteúdo

| Seção | Controle | Comportamento |
|---|---|---|
| Notch | caixa "Mostrar o notch na tela" | marcada = notch visível; muda e salva na hora (FR-004) |
| Notch | "Tamanho: {n}%" com `−`, `+` e "Tamanho padrão" | passos de 10%; `+` desabilitado em 200%, `−` em 50%, "Tamanho padrão" em 100% (FR-010) |
| Notch | lista de avisos do tema | aparece só se houver: "Tema com erro ({motivo}): usando o padrão." e "Tema com contraste baixo: o texto pode ficar ilegível." (o motivo nunca traz o conteúdo do arquivo) |
| Windows | caixa "Iniciar com o Windows" | reflete o estado real a cada abertura da tela; liga ou desliga (FR-019) |
| Sobre | "AI Notch v{versão}" | informativo |
| Sobre | botão "Atualizar para v{nova}" / "Atualizando para v{nova}…" | aparece quando há versão nova; desabilitado durante o download; sem versão nova, mostra "Você está na versão mais recente." |

## Comandos (IPC)

Só a janela `settings` recebe esses comandos ([capabilities/settings.json](../../../src-tauri/capabilities/settings.json), apenas `core:default`). Todos devolvem a visão completa (`SettingsView`).

| Comando | Argumentos | Efeito |
|---|---|---|
| `get_settings` | — | lê o estado atual |
| `set_notch_visible` | `visible: boolean` | mostra ou esconde o notch |
| `change_size` | `steps: number` (+1, −1, 0 = padrão) | muda a escala e salva |
| `set_autostart` | `enabled: boolean` | liga ou desliga o início com o Windows |
| `install_update` | — | começa a atualização disponível |

`SettingsView`: `version`, `visible`, `scalePercent`, `canGrow`, `canShrink`, `isDefaultSize`, `autostart`, `warnings: string[]`, `update: { label, enabled } | null`.

Evento `settings://changed` (payload `SettingsView`): enviado à tela aberta quando algo muda por fora dela (atualização encontrada ou em andamento, notch mostrado por segunda instância, tamanho mudado pela borda).
