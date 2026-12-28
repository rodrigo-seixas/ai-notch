# Especificação da Feature: Instalador assinado pela SignPath

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-28

**Status**: Rascunho

**Entrada**: descrição do usuário: "Assinar o instalador pela SignPath Foundation (decidido pelo Rodrigo em 28/12/2026; a Microsoft Store é plano B só se a SignPath recusar). O instalador e os artefatos do auto-update saem assinados pelo CI, mantendo o instalador atual e o auto-update, sem quebrar quem já instalou."

## Contexto

O Microsoft Defender barra o instalador do AI Notch como ameaça em parte dos downloads (v0.6.0 e v0.6.1), embora a varredura do próprio Defender no CI não ache nada. A causa provável é o instalador não ter assinatura digital. Opções e decisão em [docs/assinatura-instalador.md](../../docs/assinatura-instalador.md).

A SignPath Foundation assina de graça projetos de código aberto, desde que o projeto cumpra as regras dela ([signpath.org/terms](https://signpath.org/terms), lidas em 28/12/2026). Esta spec cobre o que o projeto precisa ter para pedir a adesão e, depois de aceito, para cada versão sair assinada.

**Decidido**: SignPath agora; Microsoft Store só se a SignPath recusar. O instalador por usuário e o auto-update continuam; a chave do updater não muda.

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Projeto pronto para pedir a adesão (Prioridade: P1)

Antes de qualquer assinatura, o projeto precisa cumprir as regras públicas da SignPath: página de política de assinatura, política de privacidade, papéis da equipe, descrição do app na página de download. O Rodrigo pede a adesão com tudo isso pronto.

**Por que esta prioridade**: sem a adesão aceita não há assinatura. É também a parte que depende só do projeto, e pode ser feita já.

**Teste independente**: conferir, item por item, a lista de regras da SignPath (research desta spec) contra o README, a página de releases e o instalador.

**Cenários de aceitação**:

1. **Dado** o README do repositório, **Quando** alguém abre a página inicial, **Então** encontra a seção "Política de assinatura de código", que diz que a assinatura é gratuita pela SignPath.io com certificado da SignPath Foundation, lista os papéis (autor, revisor, aprovador) com os membros e leva à política de privacidade.
2. **Dado** a página de uma versão no GitHub Releases, **Quando** alguém vai baixar o instalador, **Então** vê a descrição do que o app faz e o link para a política de assinatura.
3. **Dado** a política de privacidade, **Quando** alguém a lê, **Então** fica sabendo exatamente o que o app envia e para onde: o login de cada IA vai só ao endereço oficial daquela IA, para buscar o consumo; a busca de atualizações consulta o GitHub; sem o WebView2, o instalador baixa o da Microsoft; nada mais sai do computador.
4. **Dado** o instalador, **Quando** o usuário instala, **Então** vê, antes de instalar, o resumo da política de privacidade, o aviso de que o app passa a iniciar com o Windows (e onde desligar) e o aviso de que o WebView2 da Microsoft pode ser baixado.

---

### História de Usuário 2 - Busca de atualizações que o usuário pode desligar (Prioridade: P1)

A SignPath pede que todo envio de dados que o usuário não pediu possa ser desligado. A busca automática de atualizações é o único envio desse tipo no AI Notch. O usuário passa a ter uma opção nas Configurações para ligar ou desligar essa busca.

**Por que esta prioridade**: é regra da adesão e muda o comportamento do app.

**Teste independente**: desligar a opção, reiniciar o app e confirmar que ele não procura atualizações; ligar de novo e confirmar que volta a procurar.

**Cenários de aceitação**:

1. **Dado** uma instalação nova, **Quando** o usuário abre as Configurações, **Então** vê "Procurar atualizações automaticamente" ligada.
2. **Dado** a opção desligada, **Quando** o app inicia ou passa o intervalo de verificação, **Então** ele não consulta o servidor de atualizações.
3. **Dado** a opção desligada, **Quando** o app é reiniciado, **Então** a escolha continua valendo.
4. **Dado** quem atualiza de uma versão anterior, **Quando** a versão nova abre pela primeira vez, **Então** a opção aparece ligada, como era o comportamento antes.

---

### História de Usuário 3 - Cada versão sai assinada, com aprovação do Rodrigo (Prioridade: P2)

Depois da adesão aceita, ao publicar uma versão, o CI gera o instalador e o envia para assinatura. A assinatura só acontece depois que o Rodrigo aprova o pedido. O instalador assinado é o que vai para o GitHub Releases e para o auto-update.

**Por que esta prioridade**: é o objetivo final, mas depende da aceitação da SignPath, que não está nas mãos do projeto.

**Teste independente**: publicar uma versão de teste, aprovar o pedido e conferir a assinatura do instalador baixado nas propriedades do arquivo no Windows.

**Cenários de aceitação**:

1. **Dado** uma versão publicada pelo fluxo de release, **Quando** o Rodrigo aprova o pedido de assinatura, **Então** o instalador publicado mostra a assinatura válida com o editor da SignPath Foundation nas propriedades do arquivo.
2. **Dado** um pedido de assinatura sem aprovação, **Quando** o fluxo chega à publicação, **Então** nada é publicado como versão final.
3. **Dado** um usuário com uma versão anterior instalada, **Quando** o app encontra a versão assinada, **Então** ela é baixada, conferida pela chave do updater e instalada normalmente.
4. **Dado** os metadados do instalador e do executável, **Quando** alguém confere as propriedades, **Então** o nome do produto é "AI Notch" e a versão é a mesma da release.

### Casos de Borda

- A SignPath recusa a adesão: o fluxo de release continua publicando sem assinatura, como hoje, e a decisão volta para o Rodrigo (plano B: Microsoft Store, com spec própria).
- A aprovação não acontece (o Rodrigo não aprova, ou a SignPath fica fora do ar): a versão não é publicada como final; o fluxo pode ser repetido depois.
- O auto-update baixa o instalador assinado: a conferência da chave do updater tem que continuar passando. A assinatura do Windows não pode invalidar a assinatura do updater (a ordem importa: primeiro o Windows, depois o updater).
- Mesmo assinado, o SmartScreen e o Defender podem avisar nas primeiras versões, porque o certificado começa sem reputação. O README diz isso com honestidade.
- Opção desligada com uma versão nova já avisada: o "Atualizar para…" continua valendo, porque o clique é pedido do usuário.
- Opção de atualização desligada e o usuário quer atualizar: ele baixa pelo link da página de releases, como na primeira instalação.

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: O README DEVE ter a seção "Política de assinatura de código" com: a frase de que a assinatura é gratuita pela SignPath.io com certificado da SignPath Foundation; os papéis autor, revisor e aprovador com os membros (hoje, o Rodrigo nos três); o link para a política de privacidade.
- **FR-002**: O texto de cada versão no GitHub Releases DEVE ter a descrição curta do app e o link para a política de assinatura, gerados pelo fluxo de release.
- **FR-003**: O projeto DEVE ter a política de privacidade em `PRIVACY.md` (português), dizendo o que o app envia, para onde e por quê, e que nenhum token, chave ou e-mail vai para outro lugar.
- **FR-004**: O instalador DEVE mostrar, antes de instalar, o resumo da política de privacidade com o link completo para `PRIVACY.md`, o aviso de início com o Windows e o do WebView2.
- **FR-005**: As Configurações DEVEM ter a opção "Procurar atualizações automaticamente", ligada por padrão, gravada nas preferências.
- **FR-006**: Com a opção desligada, o app NÃO DEVE consultar o servidor de atualizações, nem ao abrir nem depois.
- **FR-007**: O fluxo de release DEVE, quando a assinatura estiver configurada, enviar o instalador à SignPath, esperar a aprovação e usar o arquivo assinado tanto no GitHub Releases quanto no pacote do auto-update.
- **FR-008**: A assinatura do updater DEVE ser gerada sobre o instalador já assinado pelo Windows, para o auto-update continuar funcionando para quem já instalou.
- **FR-009**: Sem a assinatura configurada (adesão ainda não aceita), o fluxo de release DEVE continuar funcionando como hoje, sem assinatura do Windows.
- **FR-010**: O nome do produto nos metadados do instalador e do executável DEVE ser "AI Notch", e a versão DEVE ser a da release (já conferida pelo `check-version`).
- **FR-011**: O README DEVE trocar a explicação "Por que o SmartScreen avisa" pelo estado real: assinado pela SignPath quando a adesão sair, com o aviso de que os primeiros downloads ainda podem ter alerta.
- **FR-012**: A desinstalação DEVE continuar disponível em "Aplicativos instalados" do Windows (já existe; fica como critério de regressão).
- **FR-013**: Nenhum segredo da SignPath pode aparecer em log, artefato ou repositório; eles ficam só nos segredos do GitHub, configurados pelo Rodrigo.

### Entidades Principais

- **Preferência de atualização**: liga ou desliga a busca automática; padrão ligado; vale para quem atualiza de versão anterior.
- **Pedido de assinatura**: um por versão; tem o instalador gerado pelo CI e o estado (aguardando aprovação, aprovado, recusado); só o aprovado vira release final.

## Critérios de Sucesso *(obrigatório)*

### Resultados Mensuráveis

- **SC-001**: Todos os itens da lista de regras da SignPath que dependem do projeto estão cumpridos e conferidos antes do pedido de adesão (lista em research.md, 100% marcada).
- **SC-002**: Com a busca de atualizações desligada, o app faz zero consultas ao servidor de atualizações em 24 horas ligado (conferido por teste com vários ciclos do laço e, na tela, por alguns minutos depois de abrir).
- **SC-003**: Depois da adesão, 100% das versões publicadas têm assinatura válida no Windows, e o auto-update de uma versão anterior para a assinada funciona na primeira tentativa.
- **SC-004**: Na primeira versão assinada, o Rodrigo baixa o instalador pelo navegador e instala sem o Defender pôr o arquivo em quarentena. Avisos do SmartScreen por reputação ainda podem aparecer e ficam registrados, não bloqueiam a spec.
- **SC-005**: Publicar uma versão assinada não pede ao Rodrigo mais que dois passos manuais além dos de hoje (aprovar o pedido na SignPath e, se preciso, conferir a assinatura).

## Premissas

- O repositório é público, com licença MIT, e o build roda no GitHub Actions a partir do código: já cumpre as regras de licença e de build verificável.
- Só o Rodrigo faz os passos de conta: ativar MFA no GitHub e na SignPath, criar a conta, pedir a adesão e cadastrar os segredos no GitHub. O Claude prepara o projeto e a documentação, mas não cria conta nem cadastra segredo.
- A aceitação é a critério da SignPath e não tem recurso. O prazo de resposta é desconhecido; as histórias 1 e 2 entregam valor mesmo sem a resposta.
- A busca de atualizações é o único envio de dados que o usuário não pede diretamente. A busca do consumo das IAs é a função do app, pedida pelo usuário ao fazer login em cada IA.
- O nome "AI Notch" já é o nome do produto no instalador; o repositório se chama `ai-notch`. Se a SignPath exigir o mesmo texto, o ajuste fica no pedido de adesão.
- O detalhe de como o CI conversa com a SignPath (ação pronta, ordem dos passos com o updater) fica no plan e no research.

## Fora de Escopo

- Microsoft Store e pacote MSIX (plano B, com spec própria se a SignPath recusar).
- Certificado comprado e Azure Artifact Signing.
- Troca da chave do updater.
- Assinar outras coisas além do instalador e do executável do app.
