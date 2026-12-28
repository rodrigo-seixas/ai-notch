# Quickstart: validação da spec 004b no Windows

Pré-requisito: o instalador do PR, com o hash conferido (`Get-FileHash`).

## Cenário A: traço e Fade (história 1, PR 1)

1. Ligue o modo escondido e deixe o notch no topo, sobre um papel de parede escuro. Ache o traço (SC-001) e confira a borda clara.
2. Abra uma janela branca atrás do traço e ache o traço de novo.
3. O traço deve ter cerca de metade da largura do notch. Clique logo abaixo dele e ao lado dele: o clique chega ao app de baixo (SC-003).
4. Com o Fade, pare o mouse no traço e tire: a transição deve ser visível (SC-002). Entre e saia rápido: o notch não pisca.
5. Repita na base.

## Cenário B: atalho (história 2, PR 2)

1. Em Configurações → Aparência, clique em "Gravar atalho" e aperte Ctrl+Alt+N.
2. Com o notch escondido e outro app em foco, aperte o atalho: o notch aparece (SC-004). Aperte de novo: volta ao traço.
3. Tente gravar uma combinação que o Windows usa (por exemplo, Win+L ou Ctrl+Alt+Del): deve aparecer o aviso, e o atalho anterior deve continuar.
4. Feche o notch pela bandeja e aperte o atalho: ele volta.
5. Reinicie o app: o atalho continua (SC-005).

## Cenário C: Zoom e Desfoque (história 3, PR 3)

1. Escolha Zoom e veja o notch crescer a partir do traço, no topo e na base.
2. Escolha Desfoque e veja o notch ganhar nitidez.
3. Grave um vídeo curto: com o notch visível, o percentual fica nítido e no lugar (SC-006).
4. Desligue as animações no Windows (Configurações → Acessibilidade → Efeitos visuais) e confira que os efeitos não animam.

## Medição (todos os PRs)

Com o notch parado por um minuto, a memória fica abaixo de 50 MB e a CPU abaixo de 1% (SC-007).
