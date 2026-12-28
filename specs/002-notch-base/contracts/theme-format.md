# Contrato: formato do tema (versão 1)

Arquivo JSON em UTF-8. Temas do usuário ficam em `%APPDATA%\com.rodrigoseixas.ainotch\themes\<id>.json`. Regras de cada campo em [data-model.md](../data-model.md#tema-theme).

## Tema padrão (embutido)

```json
{
  "formatVersion": 1,
  "id": "padrao",
  "name": "Padrão",
  "shape": "pill",
  "size": { "width": 240, "height": 43.2 },
  "cornerRadius": 21.6,
  "colors": { "background": "#111111F2", "text": "#F5F5F5", "border": "#FFFFFF1A" },
  "borderWidth": 1,
  "shadow": { "x": 0, "y": 2, "blur": 8, "color": "#00000059" },
  "font": { "family": "Segoe UI Variable", "size": 15.6, "weight": 600 },
  "opacity": 1,
  "showIcon": true
}
```

Os valores acima são proposta para o visual inicial; mudá-los é só editar este arquivo.

**Mudança na v0.5.1 (28/12/2026)**: a pedido do Rodrigo, o 120% de antes virou o 100% novo. O tema padrão ficou 20% maior em tudo o que é medida (pílula 240×43,2, raio 21,6, fonte 15,6, `usage.ringWidth` 3,6, `usage.card.width` 336, `usage.card.cornerRadius` 14,4). As preferências salvas passam da versão 1 para a 2: com o tema padrão, a escala é dividida por 1,2, para o notch continuar do mesmo tamanho na tela de quem já usava.

## Campo `shape` e seção `shapes` (spec 006)

Opcionais. `shape` é `pill` (padrão), `card` ou `drop`; um valor desconhecido invalida o tema. A seção `shapes` traz as medidas do Cartão e da Gota. Campos, faixas, padrões e regras entre campos em [specs/006-formas-notch/contracts/theme-shapes.md](../../006-formas-notch/contracts/theme-shapes.md).

## Seção `visibility` (spec 004)

Opcional; traço, tempos e efeito do modo escondido. Campos, faixas e padrões em [specs/004-visibilidade-notch/contracts/theme-visibility.md](../../004-visibilidade-notch/contracts/theme-visibility.md). O `opacity` do tema passa a ser o padrão da opacidade em repouso, arredondado a 10% e limitado a 30%–100%.

A spec 004b acrescenta `stripLength` e `stripBorderColor`, muda os padrões do traço e do Fade e aceita os efeitos `zoom` e `blur`: veja [specs/004b-atalho-efeitos/contracts/theme-visibility-004b.md](../../004b-atalho-efeitos/contracts/theme-visibility-004b.md).

## Validação

- Campo obrigatório ausente, tipo errado ou valor fora da faixa: o tema é **inválido** e o app usa o padrão (FR-014).
- Campo desconhecido: ignorado (para temas de versões futuras abrirem nas antigas sem erro).
- `formatVersion` maior que 1: o tema é inválido nesta versão do app.
- Arquivo maior que 64 KB: inválido (evita carregar algo que não é um tema).

## Mapeamento para variáveis CSS (frontend)

| Campo | Variável |
|---|---|
| `size.width × scale` / `size.height × scale` | `--notch-width` / `--notch-height` |
| `cornerRadius × scale` | `--notch-radius` |
| `colors.background` / `colors.text` / `colors.border` | `--notch-bg` / `--notch-fg` / `--notch-border-color` |
| `borderWidth` | `--notch-border-width` |
| `shadow` | `--notch-shadow` |
| `font.family` / `font.size × scale` / `font.weight` | `--notch-font-family` / `--notch-font-size` / `--notch-font-weight` |
| `opacity` | `--notch-opacity` |
| `showIcon` | `--notch-icon-display` (`inline-block` ou `none`) |
| margem da janela (calculada pelo Rust) | `--notch-margin` |
