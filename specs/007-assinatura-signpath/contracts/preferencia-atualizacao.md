# Contrato: opção "Procurar atualizações automaticamente"

## Comando `set_auto_update`

- Entrada: `{ enabled: boolean }`
- Efeito: grava `autoUpdate` nas preferências. Com `true`, pede uma verificação na hora.
- Saída: a `SettingsView` atual, com `update.autoUpdate` refletindo o valor.
- Permissão: só a janela de Configurações (`capabilities/settings.json`).

## `SettingsView`

Campo novo em `update`: `autoUpdate: boolean` (sempre presente; `true` quando a preferência está ausente).

## Tela

Caixa de seleção "Procurar atualizações automaticamente" na seção de atualização, com o texto de ajuda: "Desligada, o AI Notch não consulta o GitHub. Para atualizar, baixe a versão nova pela página de releases."
