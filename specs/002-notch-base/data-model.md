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
| `font.family` | texto | Obrigatório; nome de fonte do sistema ou uma das fontes embutidas |
| `font.size` | número | Obrigatório; de 9 a 32 |
| `font.weight` | número | Opcional; de 100 a 900; padrão 600 |
| `opacity` | número | Opcional; de 0,2 a 1; padrão 1 |

**Regras derivadas**:
- `contrastRatio`: calculado pelo Rust (fórmula WCAG 2.1) entre `colors.text` e `colors.background`, considerando a transparência sobre fundo preto (pior caso). Abaixo de 4,5 gera o aviso de contraste (FR-015).
- O tema padrão (`id: "padrao"`) é embutido e sempre válido; um teste garante isso.

## Preferências (`Preferences`)

Arquivo `preferences.json` na pasta de configuração do app. Campos ausentes assumem o padrão; um arquivo ilegível é tratado como ausente e regravado.

| Campo | Tipo | Padrão | Regra |
|---|---|---|---|
| `version` | inteiro | `1` | Versão do formato do arquivo |
| `activeTheme` | texto | `"padrao"` | `id` de um tema; se não existir ou for inválido, usa o padrão |
| `visible` | booleano | `true` | FR-004 |
| `scale` | número | `1.0` | De 0,5 a 2,0, em passos de 0,1 pelo menu; o arraste de borda arredonda para 0,01 |
| `position` | objeto ou nulo | `null` | `{ monitorName, monitorWorkArea: {x,y,width,height}, centerX, centerY }` em px lógicos, relativos à área útil do monitor |
| `autostartInitialized` | booleano | `false` | Fica `true` depois que o app ligou o início automático pela primeira vez (R5) |

## Decisão de posição (função pura)

Entradas: preferências, lista de monitores (nome, área útil e escala) e tamanho da pílula já escalado.

1. Se `position` é nulo, ou se nenhum monitor tem o mesmo `monitorName`, use o padrão: centro horizontal da área útil da tela principal e topo da área útil + `size.height/2 × scale` + 8 px.
2. Senão, converta o centro salvo para a área útil atual do monitor encontrado. Se a área útil mudou de tamanho, mantenha a posição proporcional.
3. Ajuste para a pílula ficar inteira dentro da área útil (FR-007).

## Estado do notch em execução

| Estado | Menu da bandeja | Janela |
|---|---|---|
| Visível | "Esconder notch" | mostrada |
| Escondido | "Mostrar notch" | oculta (o processo continua) |

Transições: item do menu (alterna e salva); segunda execução do atalho → Visível (FR-005).
