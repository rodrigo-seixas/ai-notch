# Quickstart: Instalador assinado pela SignPath

## Cenário A: entrega 1 (0.9.0)

1. Abra o README no GitHub: a seção "Política de assinatura de código" lista os papéis e leva à política de privacidade.
2. Rode o instalador: antes de instalar, aparece a tela com o resumo da privacidade e a licença.
3. Abra as Configurações: "Procurar atualizações automaticamente" está ligada.
4. Desligue, feche e abra o app: a opção continua desligada. Com o Monitor de Recursos (aba Rede), o app não acessa o GitHub por alguns minutos depois de abrir.
5. Ligue de novo: o app procura atualização na hora.
6. Publique a 0.9.0 pelo botão: o texto da release tem a descrição e os links.
7. A tela do instalador avisa do início com o Windows e do WebView2, com os acentos certos e sem caractere estranho na primeira linha. Ao atualizar da 0.8.1 pelo app, essa tela não aparece (atualização passiva).
8. Leia a `PRIVACY.md`: os endereços e as mudanças batem com o que o app faz.
9. Desinstale por Configurações do Windows → Aplicativos instalados e instale de novo: funciona (regressão, FR-012).

## Antes da entrega 2 (passos do Rodrigo)

1. MFA no GitHub e na SignPath.
2. Pedido de adesão na SignPath Foundation com o link do repositório.
3. Depois de aceito: projeto, política com aprovação manual, segredos e variáveis do contrato `release-assinado.md`.

## Cenário B: entrega 2

1. Publique uma versão pelo botão e aprove o pedido na SignPath.
2. Baixe o instalador pelo navegador: propriedades do arquivo → Assinaturas digitais → SignPath Foundation, válida.
3. Num computador com a versão anterior, espere o aviso de atualização e atualize: instala sem erro de assinatura.
4. Propriedades → Detalhes do instalador e do executável instalado: nome do produto "AI Notch" e a versão da release (FR-010).
5. Publique outra versão de teste e recuse o pedido (ou deixe expirar): o release continua em rascunho e nada vira "latest".
6. Registre se o Defender ou o SmartScreen ainda avisaram.
