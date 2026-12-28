# Quickstart: Instalador assinado pela SignPath

## Cenário A: entrega 1 (0.9.0)

1. Abra o README no GitHub: a seção "Política de assinatura de código" lista os papéis e leva à política de privacidade.
2. Rode o instalador: antes de instalar, aparece a tela com o resumo da privacidade e a licença.
3. Abra as Configurações: "Procurar atualizações automaticamente" está ligada.
4. Desligue, feche e abra o app: a opção continua desligada. Com o Monitor de Recursos (aba Rede), o app não acessa o GitHub por alguns minutos depois de abrir.
5. Ligue de novo: o app procura atualização na hora.
6. Publique a 0.9.0 pelo botão: o texto da release tem a descrição e os links.

## Antes da entrega 2 (passos do Rodrigo)

1. MFA no GitHub e na SignPath.
2. Pedido de adesão na SignPath Foundation com o link do repositório.
3. Depois de aceito: projeto, política com aprovação manual, segredos e variáveis do contrato `release-assinado.md`.

## Cenário B: entrega 2

1. Publique uma versão pelo botão e aprove o pedido na SignPath.
2. Baixe o instalador pelo navegador: propriedades do arquivo → Assinaturas digitais → SignPath Foundation, válida.
3. Num computador com a versão anterior, espere o aviso de atualização e atualize: instala sem erro de assinatura.
4. Registre se o Defender ou o SmartScreen ainda avisaram.
