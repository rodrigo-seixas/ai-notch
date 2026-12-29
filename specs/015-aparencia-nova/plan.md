# Plano de implementação: Tamanhos padronizados e nova tela de Aparência

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-29 | **Spec**: [spec.md](spec.md)

## Decisões

- **R1 Anel e ícone iguais**: `--ring-size` passa a vir da altura do tema (60% dela, já na escala), igual em todas as formas, e `--notch-logo-size` é metade dele (13 px em 100%). O selo do Furo e o ícone das partes sem anel usam esse valor.
- **R2 Percentual do Furo**: sai do SVG (que escalava com o desenho) e vira texto HTML sobre o anel, na fonte do tema. O anel do Furo tem 3,2 × a fonte, com o miolo que cabe "100%"; com o anel da semana, o desenho cresce 46/36, como na Pílula. O furo padrão passa de 44 para 64 px (proposta do Claude no card ao Rodrigo; ele pode escolher a cápsula).
- **R3 Ícone do app**: sai da Pílula, do Dividido e do Líquido; fica só no Furo vazio, onde não cabe o nome.
- **R4 Pré-visualização**: o Rust manda na visão das Configurações o `NotchState` de pré-visualização (`preview_state`: forma escolhida, sempre no topo, visível, sem card). A tela desenha o mesmo componente do notch dentro de um quadro, com as variáveis do tema no próprio quadro. "Testar animação" esconde, espera 500 ms e mostra, usando as mesmas classes (e o filtro do Dissolver).
- **R5 Controles**: os rádios continuam rádios (teclado e leitor de tela), escondidos só da vista dentro de cartões, segmentos e pílulas. Anel e modo são `radiogroup` com título.
- **R6 Rodapé**: "Descartar" desfaz e deixa a tela aberta; Esc e X desfazem e fecham (Cancelar de antes).
- **R7 Janela**: 900 × 700, redimensionável até 720 × 520, escura sempre, conteúdo rolando.
