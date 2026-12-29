# Validação rápida: Ajustes das Configurações e IA não conectada

## Cenário A: no Windows (Rodrigo)

1. Instale a versão 0.11.0 por cima da 0.10.0.
2. **Salvar**: abra as Configurações, mude a forma, clique em Salvar. A tela continua aberta, aparece "Alterações salvas" e o Salvar fica cinza. Mude o efeito e clique em Cancelar: só o efeito volta.
3. **Atalho**: em Geral, marque Ctrl e Alt e escolha N. A prévia mostra "Ctrl + Alt + N" e o atalho funciona. Escolha uma combinação que outro app usa (por exemplo, Ctrl + Alt + Delete não está na lista; tente uma do seu uso): aparece o aviso e o Salvar fica desabilitado. Escolha "Nenhuma" na tecla: o atalho sai. O aviso de "em uso" só aparece para atalhos globais de outros apps; um atalho interno do navegador, por exemplo, não é detectado pelo Windows.
3a. Com o foco na lista de teclas (fechada), aperte Esc: a tela faz o mesmo que Cancelar. Com a lista aberta, o Esc só fecha a lista. Diga se isso incomoda.
4. **Provedores**: confira o ícone oficial, o nome, a última leitura em letra pequena e o ícone de estado à direita (verde conectado, vermelho não conectado, cinza verificando ou sem dados).
5. **"!" que some**: saia da conta do Codex (ou use um usuário do Windows sem login no Claude). Reabra o app: a IA aparece só como "!" vermelho. Depois de 3 a 3,5 minutos, ela some e a forma encolhe.
6. Com o login vencido (se acontecer), o "!" fica.
