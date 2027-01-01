# Especificação da Feature: Ajustes da 0.16.0

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2027-01-01

**Status**: Rascunho

**Entrada**: teste do Rodrigo no Windows (01/01/2027, 13:59): as formas mostram "Login" quando não conseguem ler o consumo; o notch pede login do Claude com o Rodrigo conectado; as formas não ficaram numa linha como na imagem; a tela de Provedores repete as IAs e não deixa ligar, desligar nem ordenar ("Não foi possível aplicar a mudança").

## Esclarecimentos

### Sessão 2027-01-01

- P: Por que a lista não aplicava? → R: o comando `set_notch_providers` não estava no manifesto do app nem na permissão da tela de Configurações; nos testes (sem o Tauri) passava, no app instalado era recusado.
- P: O que mostrar quando a leitura falha? → R (Rodrigo): só o "!"; ao passar o mouse, o card diz o que houve e o que fazer.
- P: Login do Claude com o Rodrigo conectado? → R: hipótese enviada ao Rodrigo, aguardando o teste dele: o AI Notch lê o login do Claude Code no computador, que vence em poucas horas e só se renova quando o Claude Code roda; o chat do Claude não renova esse login.

## Requisitos *(obrigatório)*

- **FR-001**: Todo comando que uma tela chama DEVE estar registrado, no manifesto e na permissão da janela, com um teste que acusa a falta.
- **FR-002**: A seção Provedores DEVE ter uma linha por IA, na ordem do notch, com o estado e, na mesma linha, as colunas "No notch" e "Ordem".
- **FR-003**: Sem leitura, toda forma DEVE mostrar só o ícone da IA e um sinal, sem texto: "!" vermelho quando a leitura falhou (login, erro) e "—" neutro quando não há falha (aguardando, dado antigo, sem medição). O estado vai no rótulo e no card ao passar o mouse, que diz o que fazer.
- **FR-004**: As seis formas DEVEM ficar numa linha na Aparência, em qualquer largura da janela.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: O Rodrigo liga, desliga e ordena as IAs no app instalado.
- **SC-002**: Nenhuma forma mostra "Login" em texto.
