# Spec 023: Desligar uma IA também para a leitura

**Entrada**: issue [#50](https://github.com/rodrigo-seixas/ai-notch/issues/50), da versão 1.1.0. Desmarcar "No notch" em Provedores só escondia a IA: o app continuava lendo o consumo dela e abrindo o CLI.

## Esclarecimentos

### Sessão 2027-01-02

- Um controle só: "No notch" desmarcado esconde a IA e para a leitura. Não há um terceiro estado "lida, mas escondida". Com isso, desmarcar é também o jeito de limitar as IAs no notch (decisão do Rodrigo na issue #55).

## Requisitos Funcionais

- **FR-001**: Com a IA desmarcada, o app NÃO DEVE ler o consumo dela, abrir o CLI, renovar o acesso nem procurar o login.
- **FR-002**: Uma leitura que já estava em andamento pode terminar; nenhuma outra começa.
- **FR-003**: Ao marcar de novo, a leitura DEVE acontecer logo, sem esperar a próxima volta, respeitando o intervalo mínimo de 5 minutos desde a última. Até lá vale a última leitura, com a idade dela.
- **FR-004**: Em Provedores, a IA desmarcada DEVE dizer "desligada, sem leitura", com ícone próprio, e não o estado antigo.
- **FR-005**: Pelo menos uma IA continua ligada (regra da spec 016).

## Critérios de Sucesso

- **SC-001**: Testes automáticos provam que a IA desligada nunca é tentada, inclusive se for desligada no meio de uma volta.
- **SC-002**: O Rodrigo desmarca uma IA e o arquivo `<ia>-tentativas.log` dela para de crescer.
