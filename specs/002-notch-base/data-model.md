# Modelo de dados: Notch base com modelo de tema

## Tema (`Theme`)

Formato completo em [contracts/theme-format.md](contracts/theme-format.md).

| Campo | Tipo | Regra |
|---|---|---|
| `formatVersion` | inteiro | Obrigatório; só `1` nesta feature |
| `id` | texto | Obrigatório; letras minúsculas, números e hífen, de 1 a 40 caracteres; único |
| `name` | texto | Obrigatório; de 1 a 60 caracteres |
| `shape` | texto | Obrigatório; só `"pill"` nesta feature |
| `size.width`, `size.height` | número (px lógicos) | Obrigatórios; largura de 80 a 600, altura de 20 a 120 e largura ≥ altura |
| `cornerRadius` | número | Opcional; de 0 a `size.height / 2`; padrão `size.height / 2` |
| `colors.background`, `colors.text` | cor | Obrigatórias; `#RRGGBB` ou `#RRGGBBAA` |
| `colors.border` | cor | Opcional; padrão transparente |
| `borderWidth` | número | Opcional; de 0 a 4; padrão 0 |
| `shadow` | objeto `{ x, y, blur, color }` | Opcional; `blur` de 0 a 24; `x` e `y` de -12 a 12 |
| `font.family` | texto | Obrigatório; de 1 a 100 caracteres; o CSS acrescenta `"Segoe UI", sans-serif` como reserva caso a fonte não exista |
| `font.size` | número | Obrigatório; de 9 a 32 |
| `font.weight` | número | Opcional; de 100 a 900; padrão 600 |
| `opacity` | número | Opcional; de 0,2 a 1; padrão 1 |
| `showIcon` | booleano | Opcional; padrão `true`; mostra o ícone do app antes do nome (FR-018) |

**Regras derivadas**:
- `contrastRatio`: calculado pelo Rust (fórmula WCAG 2.1). Como o notch é transparente e pode estar sobre qualquer coisa, o cálculo considera os dois extremos do que está atrás: (1) compõe `colors.background` com alfa × `opacity` sobre preto e sobre branco; (2) compõe `colors.text` (com seu alfa × `opacity`) sobre cada um desses fundos; (3) o contraste do tema é o **menor** dos dois resultados. Abaixo de 4,5 gera o aviso de contraste (FR-015).
- O tema padrão (`id: "padrao"`) é embutido e sempre válido; um teste garante isso.

## Preferências (`Preferences`)

Arquivo `preferences.json` na pasta de configuração do app. Campos ausentes assumem o padrão; um arquivo ilegível é tratado como ausente e regravado.

| Campo | Tipo | Padrão | Regra |
|---|---|---|---|
| `version` | inteiro | `2` | Versão do formato do arquivo. A 2 (v0.5.1) veio com o tema padrão 20% maior: ao ler a 1 com o tema padrão, a escala é dividida por 1,2 e o arquivo é regravado |
| `activeTheme` | texto | `"padrao"` | `id` de um tema; se não existir ou for inválido, usa o padrão |
| `visible` | booleano | `true` | FR-004 |
| `scale` | número | `1.0` | De 0,5 a 2,0, em passos de 0,1 pelo menu; o arraste de borda arredonda para 0,01 |
| `position` | objeto ou nulo | `null` | `{ monitorName, monitorRect: {x,y,width,height} (px físicos), fx, fy }`, com `fx` e `fy` de 0 a 1: centro da pílula em fração da área útil do monitor |
| `autostartInitialized` | booleano | `false` | Fica `true` depois que o app ligou o início automático pela primeira vez (R5) |

## Decisão de posição (função pura)

Entradas: preferências, lista de monitores (nome, área útil e escala) e tamanho da pílula já escalado.

Entradas em pixels físicos; a escala de cada monitor converte as medidas do tema (lógicas) em físicas.

1. Procure o monitor salvo pelo `monitorName`; se não achar, pelo mesmo `monitorRect`. Se `position` é nulo ou nenhum monitor bate, use o padrão: centro horizontal da área útil da tela principal e topo da área útil + metade da altura da pílula + 8 px lógicos.
2. Senão, centro = canto da área útil atual + (`fx` × largura, `fy` × altura). Por ser fração, sobrevive a mudança de resolução e de escala.
3. Ajuste para a pílula ficar inteira dentro da área útil do monitor (FR-007).
4. Ao salvar, faça o inverso: fração do centro dentro da área útil do monitor que contém o centro (ou do mais próximo).

## Estado do notch em execução

| Estado | Tela de Configurações | Janela |
|---|---|---|
| Visível | "Mostrar o notch na tela" marcada | mostrada |
| Escondido | "Mostrar o notch na tela" desmarcada | oculta (o processo continua) |

Transições: caixa da tela de Configurações (alterna e salva); segunda execução do atalho → Visível e `visible: true` salvo (FR-005), por uma função pura `on_second_instance(prefs) -> prefs` testada.
