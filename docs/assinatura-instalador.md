# Assinatura do instalador: opções e decisão

**Registrado em**: 2026-12-28, a pedido do Rodrigo.

**Decidido em 28/12/2026**: pedir a assinatura à SignPath Foundation (opção 1) agora, mantendo o instalador NSIS e o auto-update. A Microsoft Store (opção 2) só entra se a SignPath recusar o projeto.

## Problema

O Microsoft Defender barra o instalador do AI Notch como "Cavalo de Tróia" em parte dos downloads (v0.6.0 e v0.6.1). A varredura do próprio Defender no CI não acha ameaça. A causa provável, ainda sem confirmação, é a reputação: o instalador é novo, sem assinatura digital e baixado por poucas máquinas.

Paliativo em uso: conferir o SHA256 publicado no PR e restaurar da quarentena; enviar o arquivo à Microsoft como falso positivo.

## Opções

| Opção | Custo | Situação |
|---|---|---|
| 1. SignPath Foundation (projetos open source) | Grátis | **Escolhida (28/12/2026).** O repositório já é público, MIT, com build no CI. Faltam a página "Política de assinatura de código", 2FA no GitHub e na SignPath, e a aprovação manual de cada release. A aceitação fica a critério deles. |
| 2. Microsoft Store (pessoa física, grátis desde 2025) | Grátis | **Plano B**, se a SignPath recusar. A loja assina só pacotes MSIX: troca o instalador NSIS e o auto-update do Tauri pela atualização da loja. |
| 3. Certificado OV comprado | US$ 150–300/ano | **Descartada** pelo Rodrigo: projeto de estudo e portfólio, sem gasto por enquanto. |
| Azure Artifact Signing | ~US$ 10/mês | **Não disponível**: pessoa física só nos EUA e no Canadá. |

Fontes: [opções de assinatura da Microsoft](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options), [regras da SignPath Foundation](https://signpath.org/terms), [registro grátis na Microsoft Store](https://blogs.windows.com/windowsdeveloper/2025/09/10/free-developer-registration-for-individual-developers-on-microsoft-store/).

## Atualização em 28/12/2026

O formulário da SignPath tem o campo obrigatório **Reputation** (cobertura na mídia, posts, estatísticas de download, discussões). Um projeto parecido foi recusado por falta disso. Decisão do Rodrigo: **pedir só depois do lançamento**, juntando artigo, posts e downloads para esse campo. A entrega 1 da spec 007 (0.9.0) já deixa o projeto pronto; a entrega 2 espera a adesão.

## Próximo passo

Spec própria para a assinatura pela SignPath: página de política de assinatura, 2FA, integração com o CI e aprovação manual de cada release. Mesmo assinado, o certificado começa sem reputação, então alguns avisos podem continuar nas primeiras versões.
