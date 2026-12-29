# Especificação da Feature: Efeito Dissolver

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2026-12-28

**Status**: Rascunho

**Entrada**: descrição do usuário: "Efeitos (P04): dissolução." (lista de pendências do Rodrigo, 28/12/2026, para a versão 0.10.0)

## Contexto

O P04 de [docs/personalizacao.md](../../docs/personalizacao.md) pede cinco efeitos de entrada e saída: fade, deslizar, zoom, desfoque e dissolução. Os quatro primeiros saíram nas specs 004 e 004b. A dissolução ficou para o fim porque custa mais que os outros. Ela entra agora, como segunda parte da versão 0.10.0, junto com a nova tela de Configurações (spec 008, entregue) e as formas novas (spec 010).

**Decidido**:
- O efeito se chama **Dissolver** na tela e entra como sexta opção em "Ao aparecer e sumir" (Aparência).
- Respeita o "Efeitos de animação" do Windows, como os outros efeitos.

**Proposta (o Rodrigo valida no teste)**: estilo de grãos, como areia. O notch some em pontinhos espalhados e aparece juntando os pontinhos.

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Escolher o Dissolver (Prioridade: P1)

No modo escondido, o usuário escolhe "Dissolver" em Aparência. Ao passar o mouse no traço, o notch aparece juntando grãos; ao sair, ele se desfaz em grãos até sumir.

**Por que esta prioridade**: é o único item da história.

**Teste independente**: escolher Dissolver no modo escondido, passar o mouse no traço e tirar, e ver os grãos nas duas direções.

**Cenários de aceitação**:

1. **Dado** a seção Aparência, **Quando** o usuário olha "Ao aparecer e sumir", **Então** vê Nenhum, Fade, Deslizar, Zoom, Desfoque e Dissolver.
2. **Dado** o Dissolver escolhido no modo escondido, **Quando** o notch aparece, **Então** ele se forma a partir de grãos espalhados, na mesma duração dos outros efeitos.
3. **Dado** o Dissolver escolhido, **Quando** o notch some, **Então** ele se desfaz em grãos até não sobrar nada.
4. **Dado** o mouse que volta no meio do sumiço, **Quando** o notch volta a aparecer, **Então** os grãos voltam a partir do ponto em que estavam, sem pular.
5. **Dado** o Dissolver escolhido, **Quando** o app reinicia, **Então** a escolha continua.
6. **Dado** o "Efeitos de animação" desligado no Windows, **Quando** o notch aparece ou some, **Então** ele aparece e some na hora, sem grãos.
7. **Dado** o notch parado, visível ou escondido, **Quando** nada está mudando, **Então** o efeito não gasta processamento.

## Casos de Borda

- Notch na borda de baixo, em qualquer forma (pílula, cartão, gota): os grãos valem para o desenho inteiro, inclusive a sombra.
- Card de detalhes aberto: ele não usa o efeito; só a pílula se dissolve.
- Cancelar na tela de Configurações volta o efeito anterior (spec 008).
- Arquivo de preferências de uma versão antiga, sem "dissolve": continua valendo o efeito salvo. Uma versão antiga que lê "dissolve" ignora o valor desconhecido e usa o padrão (já é assim hoje).

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: A lista de efeitos DEVE ter a opção Dissolver, depois de Desfoque.
- **FR-002**: Ao aparecer, o notch DEVE se formar a partir de grãos espalhados até ficar inteiro; ao sumir, o inverso.
- **FR-003**: A duração DEVE ser a mesma dos outros efeitos (a do tema).
- **FR-004**: Uma inversão no meio (aparecer durante o sumiço, ou o contrário) DEVE continuar do ponto atual.
- **FR-005**: Com "Efeitos de animação" desligado no Windows, o efeito DEVE ser instantâneo.
- **FR-006**: Parado, o notch não DEVE ter custo de animação ou filtro.
- **FR-007**: A escolha DEVE ser salva como os outros efeitos e desfeita pelo Cancelar da tela de Configurações.
- **FR-008**: O notch inteiro, em qualquer forma e borda, DEVE dissolver junto, sem partes que fiquem para trás.

### Entidades Principais

- **Efeito**: ganha o valor Dissolver ao lado de Nenhum, Fade, Deslizar, Zoom e Desfoque.

## Critérios de Sucesso *(obrigatório)*

### Resultados Mensuráveis

- **SC-001**: O efeito dura o mesmo que os outros (320 ms no tema padrão), com variação de até um quadro.
- **SC-002**: Com o notch parado, o uso de CPU do app fica igual ao de outro efeito (conferido pelo Rodrigo no Gerenciador de Tarefas).
- **SC-003**: Em 10 idas e voltas rápidas do mouse, o notch nunca pula nem fica preso pela metade.

## Premissas

- O desenho dos grãos é o mesmo em toda animação; o que muda é quantos aparecem. Isso basta para o efeito de areia e é barato.
- O estilo final (tamanho do grão) é ajustado no teste do Rodrigo.

## Fora de Escopo

- Grãos que voam ou caem (partículas com física).
- Escolher o tamanho do grão na tela.
- Dissolver o card de detalhes.
