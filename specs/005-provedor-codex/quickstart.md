# Guia de validação: Consumo do Codex no notch

Validações no Windows pelo Rodrigo, com o instalador do CI (artefato `instalador-nsis`). Os testes automatizados rodam antes e cobrem todos os estados com o Codex falso (princípio II).

## Testes automatizados

```text
npm ci && npm run build
cd src-tauri && cargo test && cd ..
npm test
```

## Cenário 0: pré-requisito (antes de implementar, T001)

1. Instalar o Codex CLI no Windows nativo: `npm install -g @openai/codex` (precisa do Node.js).
2. `codex login status`. Esperado: diz que está logado com o ChatGPT, sem pedir login (mesmo login do app de desktop).
3. `Get-Command codex | Select-Object Source` e me mandar o caminho, para confirmar onde fica o executável (research.md R2).

## Cenário A: anel com a conta real (história 1)

1. Abrir o AI Notch. Esperado: em até alguns segundos, um segundo anel com o símbolo `{ }` e o percentual do Codex.
2. Comparar com o que o app do Codex mostra no limite mensal, em 5 momentos diferentes (SC-001).
3. Nenhuma janela de terminal pisca durante as leituras.

## Cenário A2: sem o Codex, igual à v0.3.1

Com o Codex desinstalado (ou antes de instalar), o notch e o card do Claude ficam como na v0.3.1: sem símbolo no anel e sem seção do Codex no card.

## Cenário B: card com dois provedores (história 3)

1. Parar o mouse sobre o anel do Codex. Esperado: card só do Codex, com janela "Mês", reinício, idade e "Plano Free". Passar para o anel do Claude: o card troca para o Claude, sem fechar.
2. Configurações: duas linhas, "Claude: ..." e "Codex: ...".

## Cenário C: estados (história 2)

1. Renomear temporariamente o `codex` do PATH (ou desinstalar). Esperado: sem anel do Codex; card e Configurações dizem "não instalado". Reinstalar e esperar até 5 min: o anel volta sem reabrir o app.
2. **Atenção**: o login é o mesmo do app de desktop, então `codex logout` desloga os dois. `codex logout`. Esperado: em até 5 min, "!" com o último percentual esmaecido e "Entre no Codex...". `codex login` de novo (e entrar de novo no app de desktop, se ele pedir): volta ao normal na próxima leitura.
3. Desligar a rede por mais de 15 min. Esperado: anel do Codex esmaecido, "Dado de ... atrás".
4. Fechar o AI Notch pelo Gerenciador de Tarefas logo depois de abrir (durante a primeira leitura). Esperado: nenhum processo `codex` sobra no Gerenciador de Tarefas (FR-006).

## Cenário D: login se mantém (SC-003)

Usar por 3 dias sem abrir o terminal e mandar o `codex-tentativas.log` (só horário, tipo e motivo). Meta: dado atual em pelo menos 95% do tempo com o computador ligado e com rede. O mesmo log confere o SC-005: nenhuma linha com menos de 5 min da anterior.

## Cenário E: memória (SC-004)

1. AI Notch parado: memória do grupo "AI Notch" abaixo de 50 MB.
2. Durante uma leitura (a cada 5 min), anotar o pico do processo `codex` e o pico somado, para o PR.
