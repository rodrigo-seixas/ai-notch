# Contrato: menu da bandeja (spec 002)

Amplia o menu da spec 001 ([contrato anterior](../../001-installable-skeleton/contracts/tray-menu.md)). Itens novos em negrito.

| Ordem | Item | Quando aparece | Estado | Ação |
|---|---|---|---|---|
| 1 | `AI Notch v{versão}` | sempre | desabilitado | — |
| 2a | **`Tema com erro ({motivo}): usando o padrão`** (o motivo vem da validação, por exemplo "arquivo não encontrado"; nunca inclui o conteúdo do arquivo) | tema do usuário inválido | desabilitado | — |
| 2b | **`Tema com contraste baixo: o texto pode ficar ilegível`** | contraste < 4,5:1 no tema em uso | desabilitado | — |
| 3 | `Atualizar para v{nova}` / `Atualizando…` | conforme spec 001 | conforme spec 001 | conforme spec 001 |
| 4 | separador | sempre | — | — |
| 5 | **`Esconder notch`** / **`Mostrar notch`** | sempre | habilitado | alterna a visibilidade e salva (FR-004) |
| 6 | **`Tamanho ({n}%)` ▸ `Aumentar` · `Diminuir` · `Tamanho padrão`** | sempre | `Aumentar` desabilitado em 200%, `Diminuir` em 50%, `Tamanho padrão` em 100% | passo de 10% (FR-010) |
| 7 | **`Iniciar com o Windows`** (marcável) | sempre | marcado se a entrada existe e não está desativada nas Configurações do Windows | liga (removendo a marca de desativado) ou desliga o início automático (FR-019) |
| 8 | separador | sempre | — | — |
| 9 | `Sair` | sempre | habilitado | encerra o app |

O menu é remontado ao passar o mouse sobre o ícone, para o item 7 refletir mudanças feitas nas Configurações do Windows com o app aberto.
