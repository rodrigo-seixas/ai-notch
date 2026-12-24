# Feature Specification: Esqueleto instalável (walking skeleton)

**Feature Branch**: `claude/project-thread-x2ezdt`

**Created**: 2026-12-24

**Status**: Draft

**Input**: User description: "Spec 001 do AI Notch: walking skeleton instalável. Um app vazio para Windows que instala por um instalador NSIS sem pedir administrador, abre como ícone na bandeja do sistema (com a opção Sair), roda em instância única e se atualiza sozinho quando uma versão nova é publicada no GitHub Releases. O release é gerado por GitHub Actions a partir de uma tag de versão. Objetivo: provar de ponta a ponta o ciclo de distribuição (empacotar, instalar, atualizar) antes de qualquer funcionalidade de consumo. Fora de escopo: notch, provedores, assinatura de código (o README explica o aviso do SmartScreen), início com o Windows, configurações. Ver docs/plano-inicial.md, Fase 1 (tasks 5 a 11)."

## Contexto

O AI Notch é o primeiro projeto do Rodrigo distribuído como programa instalável, e não como site. Antes de construir qualquer funcionalidade de consumo, esta feature prova que o ciclo completo de distribuição funciona: publicar uma versão, instalar a partir de um link, ver o app rodando e receber a próxima versão sem reinstalar. O app desta feature não mostra nada além de um ícone na bandeja.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Instalar e ver o app rodando (Priority: P1)

O usuário abre o README do repositório, clica no link de download, roda o instalador e, sem pedir senha de administrador, vê o ícone do AI Notch na bandeja do sistema. Passando o mouse no ícone, ele vê o nome e a versão do app. Pelo menu do ícone, ele consegue encerrar o app.

**Why this priority**: sem instalar e rodar, nenhuma outra parte do produto chega ao usuário. É o primeiro elo do ciclo de distribuição.

**Independent Test**: num Windows limpo, baixar o instalador pelo link do README, instalar com uma conta sem privilégio de administrador, confirmar o ícone na bandeja com a versão correta e encerrar pelo menu.

**Acceptance Scenarios**:

1. **Given** um Windows 10 ou 11 sem o AI Notch, **When** o usuário baixa o instalador pelo link fixo do README e o executa, **Then** a instalação termina sem pedir credenciais de administrador e o app abre ao final.
2. **Given** que o instalador não é assinado, **When** o Windows mostra o aviso de proteção (SmartScreen), **Then** o README explica em português o motivo do aviso e os cliques para prosseguir ("Mais informações" e "Executar assim mesmo").
3. **Given** o app instalado e aberto, **When** o usuário passa o mouse sobre o ícone da bandeja, **Then** vê o texto "AI Notch" seguido da versão instalada (por exemplo, "AI Notch v0.1.0").
4. **Given** o app aberto, **When** o usuário escolhe "Sair" no menu do ícone, **Then** o ícone some e nenhum processo do app continua rodando.
5. **Given** o app instalado, **When** o usuário o abre pelo atalho do menu Iniciar, **Then** o ícone aparece na bandeja.
6. **Given** o app instalado, **When** o usuário o desinstala pelas Configurações do Windows (Aplicativos), **Then** o app, seus atalhos e o ícone da bandeja são removidos.

---

### User Story 2 - Receber uma versão nova sem reinstalar (Priority: P1)

Com o app instalado, o Rodrigo publica uma versão nova. O app instalado percebe a versão nova, avisa o usuário e, com um clique, baixa, instala e reabre já na versão nova.

**Why this priority**: é o que diferencia um app instalável mantido de um arquivo que envelhece no computador. Sem isso, cada correção futura exigiria o usuário reinstalar manualmente. Divide a prioridade máxima com a história 1 porque provar o ciclo completo é o objetivo da feature.

**Independent Test**: instalar a versão N, publicar a versão N+1, abrir o app instalado e confirmar que ele oferece a atualização, aplica com um clique e passa a mostrar a versão N+1 na bandeja.

**Acceptance Scenarios**:

1. **Given** a versão N instalada e uma versão N+1 publicada, **When** o app é aberto, **Then** em até 1 minuto ele mostra uma notificação do Windows e um item "Atualizar para vN+1" no menu da bandeja.
2. **Given** o aviso de atualização, **When** o usuário escolhe "Atualizar para vN+1", **Then** o app baixa a versão nova, instala sem pedir administrador e reabre mostrando "AI Notch vN+1" na bandeja.
3. **Given** a versão N instalada e o app aberto continuamente, **When** a versão N+1 é publicada, **Then** o app percebe a versão nova em até 6 horas, sem precisar ser reaberto.
4. **Given** que não há versão mais nova publicada, **When** o app verifica atualizações, **Then** nada é exibido ao usuário.
5. **Given** um pacote de atualização que não foi assinado com a chave do projeto (ou foi alterado), **When** o app tenta aplicá-lo, **Then** a atualização é recusada, a versão instalada continua funcionando e o usuário é informado de que a atualização falhou.

---

### User Story 3 - Publicar uma versão a partir de uma marcação de versão (Priority: P2)

O Rodrigo marca uma versão nova no repositório (por exemplo, v0.1.1). Sem compilar nada na própria máquina, o processo automático gera o instalador, publica a versão com notas e deixa os arquivos que o app instalado usa para se atualizar.

**Why this priority**: torna o ciclo repetível e sem passos manuais. Fica em P2 porque a primeira versão poderia, em tese, ser publicada à mão; mas sem automação o teste da história 2 vira trabalho manual a cada ciclo.

**Independent Test**: criar a marcação v0.1.1 no repositório e confirmar que, sem nenhuma outra ação, aparece uma versão publicada contendo o instalador e as informações de atualização, e que o link fixo do README passa a baixar essa versão.

**Acceptance Scenarios**:

1. **Given** o repositório com o código da versão, **When** o Rodrigo cria a marcação de versão `vX.Y.Z`, **Then** em até 30 minutos existe uma versão publicada `vX.Y.Z` com o instalador e as informações de atualização.
2. **Given** uma versão publicada, **When** alguém abre o link fixo de download do README, **Then** baixa o instalador da versão mais recente.
3. **Given** que a versão declarada no código é diferente da marcação criada, **When** o processo automático roda, **Then** a publicação falha com uma mensagem que aponta a diferença, e nenhuma versão é publicada.
4. **Given** que a chave de assinatura de atualizações não está disponível para o processo automático, **When** ele roda, **Then** a publicação falha em vez de publicar uma versão que o app não aceitaria.

---

### User Story 4 - Uma única instância (Priority: P3)

Se o usuário abrir o AI Notch de novo enquanto ele já está rodando, nada se duplica: continua existindo um único ícone na bandeja.

**Why this priority**: evita confusão e consumo dobrado, e prepara o terreno para o notch, que não pode aparecer duas vezes. É simples e não bloqueia o ciclo de distribuição, por isso P3.

**Independent Test**: com o app aberto, abrir o atalho de novo e confirmar que continua existindo um só ícone e um só processo do app.

**Acceptance Scenarios**:

1. **Given** o app aberto, **When** o usuário abre o atalho do AI Notch de novo, **Then** continua existindo um único ícone na bandeja e um único processo do app.
2. **Given** que o app foi encerrado por "Sair", **When** o usuário abre o atalho, **Then** o app abre normalmente.

---

### Edge Cases

- **Sem internet ao abrir:** a verificação de atualização falha em silêncio, o app continua funcionando e tenta de novo em 15 minutos (e depois volta ao ciclo de 6 horas quando uma verificação der certo).
- **Download da atualização interrompido:** a versão instalada continua funcionando, o usuário é informado e pode tentar de novo pelo menu.
- **Versão publicada mais antiga que a instalada:** o app não oferece "atualização" para uma versão menor.
- **Usuário escolhe "Sair" no meio de um download de atualização:** o app encerra; a atualização é oferecida de novo na próxima abertura.
- **Instalar por cima da mesma versão:** o instalador conclui sem erro e o app continua com a mesma versão.
- **Ícones da bandeja ocultos pelo Windows:** o ícone fica na área de ícones ocultos (seta "^"); o README explica como fixá-lo.
- **Instalador da atualização falha ou é cancelado depois que o app fechou:** a versão anterior continua instalada; o usuário reabre o app pelo menu Iniciar e a atualização é oferecida de novo.
- **Verificação ou download que não respondem:** depois de um tempo limite, a verificação conta como falha silenciosa e o download conta como falha informada; o app nunca fica preso em "Atualizando".
- **Versão nova continua disponível na verificação seguinte:** o aviso não se repete e o item do menu continua lá; só um aviso novo aparece se surgir uma versão ainda mais nova.
- **Primeira execução do processo automático sem nenhuma versão anterior:** a publicação da primeira versão funciona sem depender de uma versão existente.

## Requirements *(mandatory)*

### Functional Requirements

**Instalação e execução**

- **FR-001**: O app MUST ser distribuído como um instalador único para Windows 10 e 11 que instala para o usuário atual sem pedir credenciais de administrador.
- **FR-002**: O instalador MUST criar atalho no menu Iniciar e registrar o app para desinstalação pelas Configurações do Windows.
- **FR-003**: O instalador MUST garantir a presença do componente de sistema que o app precisa para exibir sua interface, obtendo-o se a máquina não o tiver.
- **FR-004**: Ao abrir, o app MUST exibir um ícone na bandeja do sistema, sem abrir janela.
- **FR-005**: O texto exibido ao passar o mouse sobre o ícone MUST ser "AI Notch v" seguido da versão instalada.
- **FR-006**: O menu do ícone MUST ter a opção "Sair", que encerra o app por completo.
- **FR-007**: O app MUST permitir uma única instância em execução por usuário; uma segunda abertura não cria outro ícone nem outro processo.

**Atualização**

- **FR-008**: O app MUST verificar se há versão mais nova publicada ao abrir e, enquanto estiver aberto, a cada 6 horas; depois de uma verificação que falhou, MUST tentar de novo em 15 minutos.
- **FR-009**: Quando houver versão mais nova, o app MUST avisar o usuário com uma notificação do Windows e um item "Atualizar para vX.Y.Z" no menu da bandeja.
- **FR-010**: O app MUST aplicar a atualização somente depois que o usuário escolher atualizar, e MUST reabrir já na versão nova.
- **FR-011**: O app MUST aceitar apenas pacotes de atualização assinados com a chave privada do projeto, verificados com a chave pública embutida no app, e MUST recusar qualquer outro.
- **FR-012**: Falhas de verificação, de download ou de assinatura MUST deixar a versão instalada funcionando; falhas de verificação são silenciosas, falhas de download ou assinatura informam o usuário.
- **FR-013**: O app MUST ignorar versões publicadas iguais ou menores que a instalada.

**Publicação**

- **FR-013a**: Verificações e downloads MUST ter tempo limite, para que o app nunca fique preso esperando uma resposta.
- **FR-014**: A criação de uma marcação de versão `vX.Y.Z` no repositório MUST disparar automaticamente a geração do instalador e a publicação da versão, sem passos manuais.
- **FR-015**: Uma versão só MUST ficar visível como a mais recente depois que todos os seus arquivos estiverem publicados, e MUST conter o instalador, a assinatura da atualização e as informações que o app instalado usa para descobrir a versão nova (número da versão, notas e endereço de download).
- **FR-016**: O README MUST ter um link fixo que sempre baixa o instalador da versão mais recente.
- **FR-017**: A publicação MUST falhar, sem publicar nada, se a versão declarada no código for diferente da marcação ou se a chave de assinatura de atualizações não estiver disponível.
- **FR-018**: A chave privada de assinatura de atualizações MUST ficar fora do repositório, guardada como segredo do processo automático.

**Documentação**

- **FR-019**: O README MUST explicar, em português, como instalar, por que o Windows mostra o aviso de proteção (instalador não assinado) e como prosseguir, e como fixar o ícone na bandeja.

### Key Entities

- **Versão publicada**: número `vX.Y.Z`, notas da versão, instalador, assinatura da atualização e data de publicação.
- **Informações de atualização**: o que o app instalado consulta para saber se há versão nova: número da versão, notas, endereço de download e assinatura.
- **Chave de assinatura de atualizações**: par de chaves do projeto. A pública vai embutida no app; a privada fica apenas como segredo do processo de publicação.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Num Windows limpo, uma pessoa vai do link do README ao ícone na bandeja em menos de 2 minutos, sem credenciais de administrador (contando o aviso do SmartScreen).
- **SC-002**: O instalador tem menos de 15 MB.
- **SC-003**: Da criação da marcação de versão até o instalador estar disponível no link fixo, passam menos de 30 minutos, sem nenhuma ação manual.
- **SC-004**: Com o app aberto, uma versão nova é oferecida em até 1 minuto após abrir o app, ou em até 6 horas se o app já estava aberto.
- **SC-005**: Da escolha de "Atualizar" até o app reaberto na versão nova, passam menos de 1 minuto em uma conexão doméstica comum.
- **SC-006**: Parado na bandeja, o app usa menos de 50 MB de memória.
- **SC-007**: Em 100% dos testes com pacote de atualização não assinado ou alterado, a atualização é recusada e a versão instalada continua funcionando.
- **SC-008**: O ciclo completo (publicar v0.1.0, instalar, publicar v0.1.1, atualizar) é executado com sucesso pelo menos uma vez antes de a feature ser considerada entregue.

## Assumptions

- O público desta feature é o próprio Rodrigo, numa máquina Windows 10 ou 11 conectada à internet.
- O repositório é público (confirmado em 24/12/2026), então o app instalado consegue baixar as informações de atualização e o instalador das versões publicadas sem autenticação. Se o repositório virar privado, a história 2 deixa de funcionar e precisa de outra origem pública para as versões.
- O instalador não é assinado com certificado de código nesta feature (decisão do plano: pessoa física no Brasil não é elegível ao serviço barato de assinatura). O aviso do SmartScreen é esperado e documentado.
- A atualização pede confirmação do usuário em vez de ser totalmente silenciosa, porque ela reinicia o app.
- A verificação a cada 6 horas é suficiente para um app de uso pessoal; o intervalo pode mudar em specs futuras.
- Início automático com o Windows, notch, provedores de consumo e tela de configurações estão fora do escopo e entram em specs próprias.
- A primeira versão publicada será `v0.1.0`.
