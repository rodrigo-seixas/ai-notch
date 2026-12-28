# Assinatura do instalador: opções e decisão pendente

**Registrado em**: 2026-12-28, a pedido do Rodrigo. A decisão fica para o mesmo dia.

## Problema

O Microsoft Defender barra o instalador do AI Notch como "Cavalo de Tróia" em parte dos downloads (v0.6.0 e v0.6.1). A varredura do próprio Defender no CI não acha ameaça. A causa provável, ainda sem confirmação, é a reputação: o instalador é novo, sem assinatura digital e baixado por poucas máquinas.

Paliativo em uso: conferir o SHA256 publicado no PR e restaurar da quarentena; enviar o arquivo à Microsoft como falso positivo.

## Opções

| Opção | Custo | Situação |
|---|---|---|
| 1. SignPath Foundation (projetos open source) | Grátis | **Em estudo.** O repositório já é público, MIT, com build no CI. Faltam a página "Política de assinatura de código", 2FA no GitHub e na SignPath, e a aprovação manual de cada release. A aceitação fica a critério deles. |
| 2. Microsoft Store (pessoa física, grátis desde 2025) | Grátis | **Em estudo.** A loja assina só pacotes MSIX: troca o instalador NSIS e o auto-update do Tauri pela atualização da loja. |
| 3. Certificado OV comprado | US$ 150–300/ano | **Descartada** pelo Rodrigo: projeto de estudo e portfólio, sem gasto por enquanto. |
| Azure Artifact Signing | ~US$ 10/mês | **Não disponível**: pessoa física só nos EUA e no Canadá. |

Fontes: [opções de assinatura da Microsoft](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options), [regras da SignPath Foundation](https://signpath.org/terms), [registro grátis na Microsoft Store](https://blogs.windows.com/windowsdeveloper/2025/09/10/free-developer-registration-for-individual-developers-on-microsoft-store/).

## Próximo passo

O Rodrigo decide entre 1, 2 ou as duas. Depois vem uma spec própria. Trocar a forma de distribuição (opção 2) mexe no auto-update de quem já instalou.
