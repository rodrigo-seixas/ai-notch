# Guia de validação: Consumo do Claude no notch

Validações no Windows pelo Rodrigo, com o instalador do CI (artefato `instalador-nsis`). Os testes automatizados rodam antes e cobrem todos os estados com fixtures (princípio II).

## Testes automatizados

```text
npm ci && npm run build
cd src-tauri && cargo test && cd ..
npm test
npm run test:node
```

## Cenário A: anel com a conta real (história 1)

1. Com o Claude Code logado no terminal, instalar e abrir. Esperado: em até alguns segundos, anel com o percentual e o texto `{n}%`.
2. No terminal, rodar `claude` e depois `/usage`. Esperado: o percentual do notch bate com "Current session" (até 1 ponto de diferença). Repetir em 5 momentos diferentes do dia e anotar no PR (SC-001).
3. Suspender o computador por mais de 5 minutos e voltar. Esperado: em até 1 minuto depois de a rede voltar, o notch faz uma leitura nova ("Lido há agora" no card) (história 1, cenário 4).
4. Conferir a cor: abaixo de 70% verde, de 70% a 89% amarelo, 90% ou mais vermelho (se a conta chegar lá).

## Cenário B: card (história 2)

1. Parar o mouse sobre o notch. Esperado: o card abre rápido (menos de 300 ms), com "Sessão atual (5 h)", "Semana" e, se houver, as semanas por modelo, cada uma com percentual, barra e "reinicia em ... (às HH:MM)".
2. Rodapé: "Lido há N min" e o plano. Esperado: nenhum e-mail, token ou identificador.
3. Tirar o mouse. Esperado: o card fecha e o notch volta ao tamanho de antes.
4. Arrastar o notch para perto da borda de baixo e da lateral e abrir o card. Esperado: o card abre acima e/ou deslocado, sempre inteiro na tela.
5. Arrastar com o card aberto. Esperado: o notch se move normalmente e a posição salva é a da pílula.

## Cenário C: estados (história 3)

1. Desligar o Wi-Fi e esperar 20 minutos. Esperado: anel esmaecido e "Dado de N min atrás" no card. Religar: volta ao normal na próxima leitura.
2. No terminal, `claude` → `/logout`. Esperado, na próxima leitura: "Claude não conectado" (o logout apaga o login do arquivo). `/login` de novo: volta ao normal na leitura seguinte. O login expirado (`needsAuth`) é coberto pelos testes automatizados.
3. Abrir a tela de Configurações. Esperado: linha "Claude: ..." com o estado atual.
4. Os estados `backoff`, `error` e "Sem medição" são cobertos pelos testes automatizados (difíceis de provocar com a conta real).

## Cenário D: instalador (história 4)

1. Rodar o instalador do CI. Esperado: ao terminar a cópia, passa sozinho para a tela "Concluindo a instalação".
2. Depois do merge, a atualização automática da v0.2.0 para a v0.3.0 continua silenciosa, como na spec 001 (história 4, cenário 3).
3. A instalação com falha (história 4, cenário 2) não dá para provocar com segurança; o comportamento vem do NSIS (research.md R8) e fica registrado como não testado.

## Cenário E: leveza

1. Com o notch parado e o card fechado, medir a memória do grupo "AI Notch" no Gerenciador de Tarefas. Esperado: abaixo de 50 MB; CPU perto de 0% (SC-004).
