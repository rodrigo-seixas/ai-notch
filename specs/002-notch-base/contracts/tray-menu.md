# Contrato: menu da bandeja (spec 002)

Amplia o menu da spec 001 ([contrato anterior](../../001-installable-skeleton/contracts/tray-menu.md)). Itens novos em negrito.

| Ordem | Item | Quando aparece | Estado | Ação |
|---|---|---|---|---|
| 1 | `AI Notch v{versão}` | sempre | desabilitado | — |
| 2 | **`Tema com erro: usando o padrão`** | tema do usuário inválido | desabilitado | — |
| 2 | **`Tema com contraste baixo: o texto pode ficar ilegível`** | contraste < 4,5:1 | desabilitado | — |
| 3 | `Atualizar para v{nova}` / `Atualizando…` | conforme spec 001 | conforme spec 001 | conforme spec 001 |
| 4 | separador | sempre | — | — |
| 5 | **`Esconder notch`** / **`Mostrar notch`** | sempre | habilitado | alterna a visibilidade e salva (FR-004) |
| 6 | **`Tamanho` ▸ `Aumentar` · `Diminuir` · `Tamanho padrão`** | sempre | `Aumentar` desabilitado em 200%, `Diminuir` em 50% | passo de 10% (FR-010) |
| 7 | **`Iniciar com o Windows`** (marcável) | sempre | marcado conforme o estado real | liga ou desliga o início automático (FR-019) |
| 8 | separador | sempre | — | — |
| 9 | `Sair` | sempre | habilitado | encerra o app |
