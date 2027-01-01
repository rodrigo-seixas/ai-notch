# Plano de implementação: IAs escolhidas no notch, todas as formas na lateral e Aparência reorganizada

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-30 | **Spec**: [spec.md](spec.md)

## Decisões

- **R1 Preferência**: `notchProviders` nas preferências, uma lista de `{ id, shown }`. Ausente vale todas na ordem padrão; IA desconhecida, repetida ou entrada estranha é ignorada; IA que falta entra no fim, ligada (`preferences::notch_providers`).
- **R2 Uma regra só**: o `NotchState` leva `providers` (IAs ligadas, na ordem). O frontend (`notchProviders`) e o Rust (`notch_rows`) filtram e ordenam pela mesma lista; a tabela comum `tests/fixtures/notch-rows-cases.json` ganhou `chosen` e `ids`.
- **R3 Tela**: cartão "No notch" em Provedores, com caixa de marcar e setas. A última IA ligada tem `aria-disabled` (o foco não se perde). O comando `set_notch_providers` recusa uma lista sem IA ligada. O retrato do Descartar inclui a lista.
- **R4 Formas em pé**: `effective_shape` deixa de trocar as formas por Pílula nas laterais. `side_layout` troca largura e altura de toda forma menos o Cartão. A região é a da forma deitada com x e y trocados (a esquerda faz o papel do topo; a direita, o da base). No frontend, a Gota usa o mesmo caminho com `matrix(0 1 1 0 0 0)`, e as partes usam `top` e `height`, com o Líquido sumindo na vertical.
- **R5 Menu**: `.settings__tab` com `justify-content: flex-start` (a regra base dos botões centralizava).
- **R6 Aparência**: forma e efeito no mesmo cartão; anel e modo no segundo; opacidade e tamanho no último; a legenda da pré-visualização sai.
- **R7 Versão**: 0.16.0.

## Verificação da constituição

- Credenciais: nada muda na leitura de credenciais.
- Honestidade do dado: uma IA desligada some do notch, mas continua na seção Provedores com o estado real.
