# Contrato: opção "Procurar atualizações automaticamente"

## Comando `set_auto_update`

- Entrada: `{ enabled: boolean }`
- Efeito: grava `autoUpdate` nas preferências. Com `true`, pede uma verificação na hora.
- Saída: a `SettingsView` atual, com `autoUpdate` refletindo o valor.
- Permissão: só a janela de Configurações (`capabilities/settings.json`).

## `SettingsView`

Campo novo no nível de cima: `autoUpdate: boolean` (sempre presente; `true` quando a preferência está ausente). O `update` continua opcional, só com o botão de atualizar.

## Tela

Caixa de seleção "Procurar atualizações automaticamente" na seção "Sobre", junto da versão, com o texto de ajuda: "Desligada, o AI Notch não consulta o GitHub. Para atualizar, baixe a versão nova pela página de releases."
