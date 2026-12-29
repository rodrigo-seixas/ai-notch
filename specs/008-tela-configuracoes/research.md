# Pesquisa técnica: Nova tela de Configurações

## R1. Como fazer Cancelar sem mexer no núcleo

**Decisão**: manter a aplicação imediata de cada comando e desfazer no Cancelar, chamando os mesmos comandos com os valores do retrato de abertura. Uma função pura (`undoSteps(snapshot, current)`) devolve a lista de chamadas necessárias, na ordem: visível, modo, forma, efeito, opacidade, tamanho, início com o Windows, busca de atualizações, atalho.

**Por quê**: a prévia ao vivo exige aplicar na hora, e todos os comandos já salvam e já têm testes. Guardar um rascunho no Rust pediria um segundo caminho de aplicação para cada opção.

**Alternativa**: retrato no Rust e um comando `restore`. Mais código e repete efeitos colaterais (região, atalho, borda) que hoje cada comando já resolve.

**Mudanças de fora**: visível e início com o Windows também mudam fora da tela (bandeja, atalho, Configurações do Windows). Enquanto o usuário não mexe neles na tela, o valor que chega pelo evento vira a referência do Cancelar. As outras preferências só mudam pela tela, com uma exceção desejada: o tamanho feito arrastando a borda do notch com a tela aberta é desfeito pelo Cancelar.

**Conferência**: os comandos não rejeitam quando o sistema recusa (atalho em uso, início com o Windows). Depois dos passos, o Cancelar recalcula a diferença com a última resposta; se sobrar algo, a tela fica aberta com um aviso próprio, que sugere tentar de novo ou Salvar. Antes de calcular, ele espera as ações ainda em andamento, e o rodapé fica desabilitado enquanto desfaz. Esc faz o mesmo que Cancelar, menos durante a gravação do atalho.

**Ordem**: forma e modo antes do tamanho, porque mudam o layout; o tamanho por último entre os visuais, para cair exato.

## R2. Tamanho exato

A visão só tem `scalePercent` arredondado. Um tamanho feito arrastando a borda (spec 002) não é múltiplo de 10%. Entra `scale` exato na visão e `set_scale_exact(scale)`, que limita a 0,5–2 e chama `apply_scale(scale, commit=true)`.

## R3. X da janela

`getCurrentWindow().onCloseRequested` com `event.preventDefault()`, depois o Cancelar e `destroy()`. Permissão `core:window:allow-destroy` na capacidade da tela de Configurações.

## R4. Links externos

`tauri-plugin-opener` aberto só pelo Rust, num comando que recebe `"privacy"` ou `"signing"` e escolhe a URL fixa. Sem permissão do plugin para o frontend, a tela não abre URL arbitrária.

## R5. Abas verticais acessíveis

Padrão ARIA de abas: `role="tablist"` com `aria-orientation="vertical"`, cada aba com `role="tab"`, `aria-selected` e `aria-controls`; o painel com `role="tabpanel"`. Setas cima/baixo (e Home/End) movem a seleção, com `tabIndex` roving (só a selecionada tem 0).
