# Guia de validação: Notch base com modelo de tema

Validações manuais no Windows, feitas pelo Rodrigo com o instalador do CI (artefato `instalador-nsis`) ou com a versão publicada. Os testes automatizados rodam no CI.

## Testes automatizados

```text
npm ci && npm run build
cd src-tauri && cargo test && cd ..
npm run test:node
npm test            # Vitest (frontend)
```

## Cenário 0: gate de memória (antes do resto)

1. Instalar o protótipo do notch gerado pela primeira tarefa.
2. Com a pílula na tela, parada, abrir o Gerenciador de Tarefas e somar a memória de todos os processos agrupados em "AI Notch".
3. Esperado: menos de 50 MB na coluna "Memória" (SC-001) e CPU perto de 0% (SC-002).
4. No mesmo protótipo, conferir: a pílula não aparece no Alt+Tab nem na barra de tarefas; clicar em outra janela não deixa a pílula com foco; arrastar pela pílula funciona. Se passar de 50 MB, seguir a ordem de mitigação de [research.md, R6](research.md#r6-memória-abaixo-de-50-mb-risco-principal).

## Cenário A: ver o notch (história 1)

1. Instalar por cima da v0.1.1 e abrir. Esperado: pílula no topo central da tela principal em menos de 2 s (SC-003).
2. Maximizar o navegador e clicar nele. Esperado: notch continua por cima; o foco fica no navegador.
3. Conferir barra de tarefas e Alt+Tab. Esperado: o notch não aparece (a tela de Configurações, quando aberta, aparece: é uma janela normal).
4. Clicar logo ao lado da pílula. Esperado: o clique chega ao app de baixo.
5. Menu → Configurações → desmarcar "Mostrar o notch na tela", depois marcar. Esperado: some e volta no mesmo lugar.
6. Esconder e abrir o atalho de novo. Esperado: o notch volta, sem segundo ícone na bandeja.

## Cenário B: posição (história 2)

1. Arrastar pelo meio até o canto inferior direito. Sair e abrir. Esperado: mesmo lugar.
2. Arrastar até passar da borda. Esperado: volta para dentro.
3. Com dois monitores: deixar no segundo, sair, desconectar o segundo e abrir. Esperado: posição padrão na tela principal.
4. Com escalas diferentes (100% e 150%): arrastar entre os monitores. Esperado: tamanho visual coerente, sem borrão.
4a. Com o app aberto, mudar a escala do Windows (Configurações → Tela → Escala) de 100% para 125%. Esperado: o notch se ajusta, continua inteiro na tela e nítido.
4b. Arrastar o notch de um lado ao outro da tela num monitor de 60 Hz. Esperado: acompanha o cursor sem pulos visíveis (SC-005).
5. Publicar uma versão nova e atualizar. Esperado: posição e tamanho mantidos (história 2, cenário 3; história 3, cenário 5).

## Cenário C: tamanho (história 3)

1. Passar o mouse nas pontas da pílula (laterais e cantos). Esperado: cursor de redimensionar (↔). No meio, inclusive no meio das bordas de cima e de baixo: cursor normal (FR-023).
2. Arrastar uma ponta para fora até o limite e para dentro até o limite, inclusive na diagonal a partir de um canto (o tamanho segue o movimento horizontal; subir ou descer não muda o tamanho). Esperado: redimensiona (não arrasta), para em 200% e 50%, proporção mantida, centro fixo.
2a. Pegar a ponta direita e arrastar para a esquerda até passar do centro. Esperado: diminui até 50% e para, sem voltar a crescer.
3. Arrastar pelo meio da borda de cima ou de baixo. Esperado: o notch é arrastado, não redimensionado.
4. Menu → Configurações → `−`, `+` e "Tamanho padrão". Esperado: passos de 10%, o número na tela acompanha; botões desabilitados nos limites.
5. Sair e abrir. Esperado: mesmo tamanho.

## Cenário D: tema (história 4)

1. Copiar o tema padrão (contracts/theme-format.md) para `%APPDATA%\com.rodrigoseixas.ainotch\themes\teste.json`, trocar `id` para `teste` e `colors.background` para `#1E3A8AF2`, e colocar `"activeTheme": "teste"` no `preferences.json`. Reabrir. Esperado: pílula azul (SC-006).
2. Apagar uma chave obrigatória do tema e reabrir. Esperado: tema padrão e aviso "Tema com erro (motivo): usando o padrão." na tela de Configurações.
3. Trocar `colors.text` para `#222222`. Esperado: tema aplicado e aviso de contraste baixo na tela de Configurações.

## Cenário E: iniciar com o Windows (história 5)

1. Depois da primeira abertura, reiniciar o computador. Esperado: o notch abre sozinho.
2. Em Configurações, desmarcar "Iniciar com o Windows" e reiniciar. Esperado: não abre. Marcar de novo: volta a abrir.
3. Desligar pelas Configurações do Windows → Aplicativos → Inicialização e abrir a tela de Configurações do AI Notch. Esperado: caixa desmarcada.
4. Desligar pela tela de Configurações, publicar uma versão nova e atualizar. Esperado: continua desligado. Religar, atualizar de novo e reiniciar. Esperado: continua abrindo sozinho (a atualização não apaga a entrada).
5. Desinstalar e reiniciar. Esperado: nada tenta abrir.

## Cenário F: menu e tela de Configurações (FR-021, FR-022, FR-024)

1. Clicar no ícone da bandeja. Esperado: só "AI Notch v{versão}", "Configurações" e "Sair".
1a. Clicar com o botão direito no notch e na tela de Configurações. Esperado: nenhum menu do navegador (Voltar, Atualizar, Imprimir).
2. Clicar em "Configurações". Esperado: abre a tela com as seções Notch, Windows e Sobre. Clicar de novo no menu com ela aberta: a mesma tela vem para a frente, sem abrir outra.
3. Com a tela aberta, olhar a memória no Gerenciador de Tarefas; fechar a tela e olhar de novo depois de alguns segundos. Esperado: a memória volta perto do valor do Cenário 0.
4. Esconder o notch pela tela, mudar o tamanho com `+` e mostrar de novo. Esperado: volta já no tamanho novo.
5. Com a tela aberta, desligar o início em Configurações do Windows → Aplicativos → Inicialização e voltar para a tela. Esperado: a caixa "Iniciar com o Windows" aparece desmarcada.
6. Com uma versão nova publicada: esperado uma notificação do Windows pedindo para abrir Configurações e o botão "Atualizar para v{nova}" na tela.

## Uso no dia a dia

Dispensado em 26/12/2026: o Rodrigo já usa a referência há tempo e sabe o que quer (SC-007).
