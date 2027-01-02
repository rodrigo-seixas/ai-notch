# Spec 021: O notch sempre cabe na tela

**Entrada**: issues [#41](https://github.com/rodrigo-seixas/ai-notch/issues/41) e [#42](https://github.com/rodrigo-seixas/ai-notch/issues/42), da versão 1.1.0. Com 5 IAs numa lateral, a Pílula em pé fica mais alta que uma tela baixa; a linha do Gemini em Provedores não tinha teste.

## Esclarecimentos

### Sessão 2027-01-02

- Não há número máximo de IAs no notch (decisão do Rodrigo, issue #55): quem quer menos desmarca "No notch" em Provedores. Por isso o tamanho precisa se ajustar.
- Proposta adotada: reduzir o notch inteiro, na mesma proporção, em vez de apertar só o espaço entre os anéis. A forma continua a mesma e o percentual continua legível.

## História

Como usuário com várias IAs num notebook de tela baixa, quero ver o notch inteiro em qualquer borda, sem ter de descobrir qual tamanho cabe.

## Requisitos Funcionais

- **FR-001**: Em qualquer forma, borda e tamanho, o notch NUNCA DEVE passar da área útil do monitor em que está. Se o tamanho escolhido não couber, ele é desenhado no maior que couber.
- **FR-002**: O tamanho escolhido NÃO muda nas preferências: em outro monitor, ou com menos IAs, o notch volta a ele.
- **FR-003**: Com o notch reduzido, a Aparência DEVE dizer o tamanho que está na tela.
- **FR-004**: Um tamanho que cabe NUNCA DEVE ser alterado.
- **FR-005**: A linha do Gemini em Provedores DEVE ter teste do nome, do ícone, do estado e das colunas "No notch" e "Ordem".

## Limite conhecido

- Se a resolução ou a barra de tarefas mudar com o app aberto, o ajuste vem na próxima vez em que o notch for movido ou redimensionado, ou em que o número de IAs mudar.

## Critérios de Sucesso

- **SC-001**: As seis formas, com 1 a 5 IAs, nas quatro bordas e solta, cabem em 1366×768 de 50% a 175%, com a tela do Windows em 100%, 125% e 150% (teste automático).
- **SC-002**: O Rodrigo vê a Pílula com 5 IAs inteira numa lateral, no maior tamanho (validação no Windows).

## Plano

`placement::fit_scale` calcula a maior escala que cabe, e `LayoutSpec::at` a aplica em todo cálculo de layout. O `NotchRuntime` guarda a área útil do monitor do notch (`work`), atualizada ao abrir, ao soltar e ao mudar de tamanho. O frontend recebe a escala já reduzida e não refaz a conta.
