# Próximas melhorias (pedidas pelo Rodrigo em 28/12/2026)

_Registradas depois da validação da versão 0.10.0 (spec 010). Os itens 1 a 4 estão na spec 011 (versão 0.11.0, em validação pelo Rodrigo)._

## Decidido pelo Rodrigo

1. **Salvar sem fechar as Configurações.** Ao clicar em Salvar, a tela continua aberta e o botão Salvar fica desabilitado até a próxima mudança. Hoje o Salvar fecha a tela (spec 008).
2. **Gravar o atalho por seleção, não digitando.** A tela mostra campos para escolher as teclas (modificadores e tecla) e uma prévia do atalho escolhido. Se o atalho já estiver em uso, o app avisa e não deixa salvar. Isso se junta à revisão do atalho que já estava no backlog (P03).
3. **Seção Provedores das Configurações.** Cada linha mostra o ícone oficial da IA e o nome. Abaixo do nome, em fonte pequena e discreta, a última leitura. No canto direito da linha, um ícone diferente para conectado e não conectado.
4. **IA não conectada no notch.** Em vez do texto "Claude não conectado", o notch mostra só um ponto de exclamação vermelho por alguns minutos. Depois ele some, e o notch fica só com as IAs conectadas.

## Pontos de conflito do item 4 (decididos pelo Rodrigo em 29/12/2026: propostas aprovadas)

- **Sem login e login vencido são estados diferentes.** "Não conectado" (`notConnected`) é quem nunca entrou ou não usa aquela IA. "Login necessário" (`needsAuth`) é quem usava e o login venceu. Proposta: só o primeiro some depois de alguns minutos; o segundo mantém o "!" até o usuário entrar de novo, porque ele perde a medição sem saber.
- **Todas as IAs sem login.** Se nenhuma estiver conectada, o notch fica só com "AI Notch". Proposta: manter assim e deixar a seção Provedores mostrar o que falta.
- **Quanto tempo é "alguns minutos".** Proposta: 3 minutos depois de abrir o app ou de a IA cair para "não conectado", vindo do tema (princípio VII), sem valor fixo no código.
- **Voltar a aparecer.** Quando o usuário entra na IA, ela volta ao notch na próxima leitura, com a entrada animada da forma.
- **Leitor de tela.** O "!" precisa de nome acessível ("Claude: não conectado"), como os estados sem anel da spec 010.
- **Contagem de IAs.** Uma IA escondida não conta para a largura das formas nem para o "+N".
- **Estados "aguardando" e "erro".** Não mudam com este item: continuam com o sinal atual.

## Já estava no backlog

- Spec 007, segunda entrega: assinatura pela SignPath, depois do lançamento.
- Notch vertical nas laterais.
- P07: ícone escolhido pelo usuário. P09: fontes. P11: personalização do card.
- Provedores Copilot e Grok (os logos já estão no app).
- Gota com duas IAs sem leitura: o texto passa da borda (já existia antes da 0.10.0; o item 4 resolve).
- Reteste de memória e CPU, incluindo o Líquido.
