# Modelo de Dados: spec 004b

Só as mudanças sobre a [spec 004](../004-visibilidade-notch/data-model.md).

## Tema.visibility (campos novos e padrões alterados)

| Campo | Tipo | Padrão | Faixa | Observação |
|---|---|---|---|---|
| `stripThickness` | número (px na escala do notch) | **6** (era 3; 5 no primeiro teste) | 1–8 (era 1–6) | Desenho limitado a 8 px físicos |
| `stripLength` | número (fração da pílula) | 0,5 | 0,2–1,0 | Novo; centralizado |
| `stripBorderColor` | cor `#RRGGBBAA` | `#FFFFFF66` | cor válida | Novo; borda interna de 1 px |
| `effect` | `none` \| `fade` \| `slide` \| **`zoom`** \| **`blur`** | `fade` | — | Dois valores novos |
| `effectMs` | inteiro (ms) | **320** (era 180) | 0–1000 | Vale para todos os efeitos |

Fora da faixa, o tema é inválido, como na spec 004. Sem o campo, vale o padrão.

## Preferências (`preferences.json`)

| Campo | Tipo | Padrão | Regra |
|---|---|---|---|
| `visibility.effect` | ganha `zoom` e `blur` | — | Valor desconhecido = sem escolha (vale o tema) |
| `shortcut` | texto `Ctrl+Alt+N` ou ausente | ausente | Leitura tolerante: texto inválido = sem atalho, sem zerar o resto |

## Atalho (`shortcut.rs`)

- `Shortcut { ctrl, alt, shift, win: bool, key: Key }`, em que `Key` é uma letra A–Z, um dígito 0–9 ou F1–F24, sem F12.
- Validação: ao menos uma modificadora; Ctrl+Alt com Q, W, E, C ou 1–6 é recusado (FR-007, research.md R4).
- `to_string()` (texto canônico `Ctrl+Alt+N`) e `parse()` são inversos.

## Estado do atalho no runtime

- `registered: Option<Shortcut>`: o atalho que está registrado no sistema agora.
- `failed: bool`: o atalho salvo não está registrado (falhou na abertura, ao voltar da pausa ou ao voltar ao anterior). O aviso fica até dar certo.
- `notice: Option<Invalid | InUse>`: a última gravação recusada. Some na próxima tentativa.

## Estado da tela de Configurações (AppearanceView)

Ganha dois campos:
- `shortcut: string | null`: o texto canônico `Ctrl+Alt+N`. O frontend formata como "Ctrl + Alt + N".
- `shortcutError`:
  - `"invalid"`: a gravação não segue as regras;
  - `"refused"`: a combinação nova está em uso por outro app, e o atalho anterior continua;
  - `"in_use"`: o atalho salvo não está funcionando;
  - `null`: nenhum aviso.

  A gravação recusada vale mais que a falha antiga.
