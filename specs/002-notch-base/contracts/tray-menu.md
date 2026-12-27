# Contrato: menu da bandeja (spec 002)

Substitui o menu da spec 001 ([contrato anterior](../../001-installable-skeleton/contracts/tray-menu.md)). Decisão de 26/12/2026 (FR-021): o menu fica só com o essencial; tudo o que é configuração mora na [tela de Configurações](settings.md).

| Ordem | Item | Estado | Ação |
|---|---|---|---|
| 1 | `AI Notch v{versão}` | desabilitado | — |
| 2 | `Configurações` | habilitado | abre a tela de Configurações; se já estiver aberta, traz para a frente |
| 3 | separador | — | — |
| 4 | `Sair` | habilitado | encerra o app |

O menu é fixo: não muda com o tema, a atualização ou o tamanho. O aviso de atualização chega por notificação do Windows e pelo botão na tela de Configurações (FR-024).

Histórico: até a v0.1.x o menu também tinha avisos de tema, "Atualizar para v{nova}", "Esconder/Mostrar notch", "Tamanho" e "Iniciar com o Windows". Esses itens foram para a tela de Configurações.
