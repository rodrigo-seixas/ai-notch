# Contrato: interface da bandeja

Única interface com o usuário nesta feature.

## Tooltip

`AI Notch v{versão instalada}`. Exemplo: `AI Notch v0.1.0`. (FR-005)

## Menu (clique direito ou esquerdo no ícone)

| Ordem | Item | Quando aparece | Estado | Ação |
|---|---|---|---|---|
| 1 | `AI Notch v{versão}` | sempre | desabilitado (informativo) | nenhuma |
| 2 | `Atualizar para v{nova}` | estado `Available` ou `Failed` | habilitado | inicia (ou tenta de novo) o download e a instalação (FR-010) |
| 2 | `Atualizando para v{nova}…` | estado `Downloading` ou `Installing` | desabilitado | nenhuma |
| 3 | separador | sempre | — | — |
| 4 | `Sair` | sempre | habilitado | encerra o app por completo (FR-006) |

## Notificações do Windows

| Evento | Título | Texto |
|---|---|---|
| Versão nova encontrada | `AI Notch v{nova} disponível` | `Clique com o botão direito no ícone da bandeja e escolha "Atualizar".` |
| Falha de download, assinatura ou timeout | `Não foi possível atualizar para v{nova}` | `A versão v{instalada} continua funcionando. Tente de novo pelo menu da bandeja.` |

## Instância única

Abrir o atalho com o app já aberto não cria ícone nem processo novos e não mostra nada (FR-007).
