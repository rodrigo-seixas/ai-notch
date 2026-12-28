# Quickstart: validação da spec 004b no Windows

Pré-requisito: o instalador do PR, com o hash conferido (`Get-FileHash`).

## Cenário A: traço e Fade (história 1, PR 1)

1. Ligue o modo escondido e deixe o notch no topo, sobre um papel de parede escuro. Ache o traço (SC-001) e confira a borda clara.
2. Abra uma janela branca atrás do traço e ache o traço de novo.
3. O traço deve ter cerca de metade da largura do notch. Clique logo abaixo dele e ao lado dele: o clique chega ao app de baixo (SC-003).
4. A continuidade do Fade interrompido (FR-005) só dá para ver aqui, porque os testes automáticos não medem animação. Confira também se a borda clara aparece nítida em 125% e 150% de escala do Windows. Com o Fade, pare o mouse no traço e tire: a transição deve ser visível (SC-002). Entre e saia rápido: o notch não pisca.
5. Repita na base.

## Cenário B: atalho (história 2, PR 2)

1. Em Configurações → Aparência, clique em "Gravar atalho" e aperte Ctrl+Alt+N.
2. Com o Bloco de Notas em foco e o notch escondido, aperte o atalho.
   - O notch aparece (SC-004), e o Bloco de Notas continua recebendo o que você digita (FR-010).
   - Espere 3 s: o notch continua visível.
   - Aperte de novo: volta ao traço.
   - Faça isso 20 vezes.
3. Com o notch visível pelo atalho, passe o mouse sobre ele e tire: ele volta ao traço.
4. Grave a mesma combinação de novo: não aparece aviso. Tente Ctrl+Alt+Q: as Configurações recusam, por causa do AltGr.
5. Feche o notch pela bandeja e aperte o atalho: ele aparece inteiro. Repita 20 vezes (SC-004).
6. Atalho em uso por outro app:
   - Feche o AI Notch.
   - Abra um app que use Ctrl+Alt+N, ou grave o mesmo atalho no PowerToys.
   - Abra o AI Notch: as Configurações mostram o aviso de "em uso".
7. Reinicie o app e instale a versão seguinte por cima: o atalho continua (SC-005).

## Cenário C: Zoom e Desfoque (história 3, PR 3)

1. Escolha Zoom e veja o notch crescer a partir do traço, no topo e na base.
2. Escolha Desfoque e veja o notch ganhar nitidez.
3. Grave um vídeo curto: com o notch visível, o percentual fica nítido e no lugar (SC-006).
4. Desligue as animações no Windows (Configurações → Acessibilidade → Efeitos visuais) e confira que os efeitos não animam.

## Medição (todos os PRs)

Com o notch parado por um minuto, a memória fica abaixo de 50 MB e a CPU abaixo de 1% (SC-007). No PR 3, meça com o Desfoque escolhido e o notch escondido.
