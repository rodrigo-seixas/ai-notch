# Guia de validação: Notch escondido que aparece ao passar o mouse

Validações no Windows pelo Rodrigo, com o instalador do CI (artefato `instalador-nsis`).

## Testes automatizados

```text
npm ci && npm run build
cd src-tauri && cargo test && cd ..
npm test
```

## Gate (T014, antes das histórias 2 e 3)

Com uma versão que só tem o modo escondido na borda de cima:
1. Ligar "Escondido" nas Configurações. Esperado: só o traço no topo.
2. Clicar logo abaixo do traço (numa aba do navegador, por exemplo). Esperado: o clique chega ao navegador.
3. Parar o mouse no traço. Esperado: o notch aparece com fade, sem piscar em outro lugar. Tirar o mouse: some.
4. Gravar a tela mostrando e escondendo 10 vezes e conferir que nenhum quadro mostra a pílula fora do lugar.
5. Memória do "AI Notch" com o notch escondido e com ele visível.
6. Deslizar o mouse pela borda de cima, de um lado ao outro, sem parar. Esperado: o notch não aparece.
7. Desligar "Efeitos de animação" no Windows (Acessibilidade > Efeitos visuais). Esperado: aparece e some sem animação.

## Cenário A: modo escondido (história 1)

SC-001 (20 tentativas de parar no traço) e SC-002 (20 passagens rápidas pela borda). Abrir o card de cada IA com o notch chamado pelo traço; o notch não some com o card aberto.

## Cenário B: grudar na borda (história 2)

1. Soltar o notch perto do topo e perto da base. Esperado: encosta; na base, acima da barra de tarefas.
2. Com o notch na base, abrir o card 10 vezes gravando a tela (SC-006).
3. Reabrir o app: volta na mesma borda (SC-004).
4. Com o notch escondido na base, 20 tentativas de parar no traço (SC-001 na base, research.md R3).
5. Memória do "AI Notch" com o notch na base, nos dois modos (research.md R6).
6. Arrastar o notch da base para o topo e de volta: a pílula não pula.

## Cenário C: efeito e opacidade (história 3)

Cada efeito; opacidade de 30% (deve aparecer o aviso) e de 60%; reabrir e conferir que tudo voltou (SC-004). CPU parado abaixo de 1% (SC-005).
