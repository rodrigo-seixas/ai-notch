# Spec 020: Correções da 1.0.1

**Entrada**: relato do Rodrigo em 02/01/2027, depois de publicar a 1.0.0: no Furo na tela, o "!" do Claude virou uma elipse e o anel saiu do centro, na tela e na pré-visualização das Configurações (capturas `bug-furo-tela.png` e `bug-furo-previa.png`); e o login do Claude "se perde" todo dia depois de ligar o computador.

## Esclarecimentos

### Sessão 2027-01-02

- Causa do Furo: com o login vencido e uma leitura antiga, o "!" entrava ao lado do anel dentro do círculo, que só tem lugar para o anel. O "!" encolhia (elipse) e empurrava o anel. A pré-visualização usa o mesmo desenho do notch, com os dados reais, por isso mostrava o mesmo defeito.
- Causa do login: o AI Notch lê o acesso do Claude Code direto do arquivo de login e nunca o renova (ele só lê, nunca escreve). Quem renova é o próprio Claude Code, quando roda. O acesso dura poucas horas, então, depois de uma noite sem usar o Claude Code, ele vence. As outras IAs são lidas pelo próprio CLI delas, que renova o login sozinho.

## Requisitos Funcionais

- **FR-001**: No Furo na tela, o "!" de login vencido DEVE ficar num selo redondo no canto de cima do círculo, do tamanho do selo do ícone, com o anel centralizado. Nas outras formas, nada muda.
- **FR-002**: O "!" NUNCA DEVE encolher, em nenhuma forma.
- **FR-003**: As notas da release DEVEM listar as cinco IAs.
- **FR-004**: A versão DEVE passar para 1.0.1.
- **FR-005**: Com o acesso do Claude vencido (ou recusado pelo servidor), o AI Notch DEVE pedir ao Claude Code oficial `claude -p "/usage"`, que renova o acesso sem rodar o modelo, e ler de novo. O app continua só lendo o arquivo de login: quem grava o acesso novo é o Claude Code.
- **FR-006**: Depois de uma renovação que rodou, a próxima só em 30 minutos; depois de uma que falhou (sem rede no logon, por exemplo), na leitura seguinte (5 minutos). Sem janela, com tempo limite de 60 s, numa pasta própria e vazia (para não gravar sessão na pasta do app nem poluir o `/resume`), e a saída do comando é ignorada: no log só vai o resultado (`renovacao=ok|sem-efeito|espera|sem-cli|falhou`).
- Aceito (revisão de QA): a renovação roda dentro da volta de leitura, então as outras IAs podem esperar até 60 s, no máximo uma vez a cada 30 min. Risco registrado: validado no Claude Code 2.1.358; se uma versão futura deixar de tratar o `/usage` no `-p`, ele viraria uma pergunta curta ao modelo a cada 30 min enquanto o acesso estiver vencido.
- **FR-007**: Sem o Claude Code instalado, ou se a renovação falhar, o notch continua com o "!" e o card continua explicando como renovar.

## Investigação (sem mudança no app ainda)

- Sonda `scripts/claude-login-probe.ps1`: mostra só a validade do acesso antes e depois de `claude auth status` (comando oficial que não usa o modelo). Se ele renovar, o AI Notch pode chamá-lo quando o acesso vencer, como já faz com os CLIs das outras IAs. Se não renovar, a saída é deixar mais claro como renovar (pendência da spec 017).
- Teste 1 (02/01/2027, Claude Code 2.1.358): `claude auth status` NÃO renovou (o acesso continuou vencido desde 06:12). O login em si (claude.ai, plano Pro) continua válido: só o acesso de poucas horas venceu.
- Teste 2 (02/01/2027): `claude -p "/usage"` RENOVOU o acesso (de vencido desde 06:12 para válido até 23:47) e respondeu com o consumo, sem rodar o modelo. Vira o FR-005.

## Critérios de Sucesso

- **SC-002**: Depois de uma noite sem usar o Claude Code, ao ligar o computador o notch do Claude volta sozinho em até uma leitura, sem "!" (validação do Rodrigo no dia seguinte).
- **SC-001**: Com o Claude de login vencido no Furo, o "!" é um círculo e o anel fica no centro, na tela e na pré-visualização (validação do Rodrigo).
