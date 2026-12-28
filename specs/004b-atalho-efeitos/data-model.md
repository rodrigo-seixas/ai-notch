# Modelo de Dados: spec 004b

Só as mudanças sobre a [spec 004](../004-visibilidade-notch/data-model.md).

## Tema.visibility (campos novos e padrões alterados)

| Campo | Tipo | Padrão | Faixa | Observação |
|---|---|---|---|---|
| `stripThickness` | número (px na escala do notch) | **5** (era 3) | 1–8 (era 1–6) | Desenho limitado a 8 px físicos |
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

- `Shortcut { ctrl, alt, shift, win: bool, key: Key }`, em que `Key` é uma letra A–Z, um dígito 0–9 ou F1–F24.
- Validação: ao menos uma modificadora (FR-007).
- `to_string()` e `parse()` são inversos.

## Estado da tela de Configurações (AppearanceView)

Ganha `shortcut: string | null` (o texto para exibir, por exemplo "Ctrl + Alt + N") e `shortcutError: "in_use" | "invalid" | null`.
