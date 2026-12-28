# Pesquisa técnica: Instalador assinado pela SignPath

Fontes lidas em 28/12/2026: [regras da SignPath Foundation](https://signpath.org/terms), [integração com o GitHub](https://docs.signpath.io/trusted-build-systems/github), [Submit-SigningRequest](https://docs.signpath.io/powershell/Submit-SigningRequest), [exemplo de app Tauri com SignPath](https://deepwiki.com/atilladeniz/Kubeli/8.2-code-signing).

## R1. Como o CI pede a assinatura

**Decisão**: ação oficial `signpath/github-action-submit-signing-request@v3`, com o instalador enviado antes por `actions/upload-artifact@v4` no mesmo run, `wait-for-completion: true` e `output-artifact-directory` para baixar o assinado.

**Por quê**: a SignPath confere a origem pelo próprio GitHub (o artefato tem que estar guardado como artefato do workflow). Na Fundação, todos os jobs até o pedido precisam rodar em máquinas do GitHub, o que já é o caso.

**Alternativas**: o `signCommand` do Tauri chamaria a SignPath de dentro do build, mas não passa pela verificação de origem do artefato. O módulo PowerShell também não tem essa verificação.

**Risco**: a aprovação é manual. A espera padrão da ação é de 600 s; vamos subir para 3600 s. Se o Rodrigo não aprovar a tempo, o run falha sem publicar (o release fica em rascunho) e pode ser repetido. A SignPath pode ter política contra repetir runs (`github-build-policies`); se tiver, o caminho é publicar de novo pelo botão, que move a tag não publicada (comportamento que o `release.yml` já tem).

## R2. O que assinar

**Decisão**: só o instalador (`AI Notch_X.Y.Z_x64-setup.exe`).

**Por quê**: é o arquivo baixado e o que o Defender pôs em quarentena. Assinar também o executável do app pede outro pedido de assinatura antes de montar o instalador (o NSIS comprime o executável e a SignPath não assina dentro dele), ou seja, duas aprovações por versão. Fica registrado como melhoria se o Defender implicar com o executável instalado.

## R3. Ordem com a assinatura do updater

**Decisão**: a assinatura do Windows vem primeiro; depois `tauri signer sign` gera de novo o `.sig` sobre o instalador assinado, e o `latest.json` é montado com esse `.sig`.

**Por quê**: a assinatura do Windows muda os bytes do instalador. O `.sig` gerado no build não confere mais com o arquivo publicado, e o auto-update de quem já instalou falharia na conferência. O exemplo do Kubeli não regera o `.sig`; não vamos copiar isso.

**Como**: no caminho assinado, o build usa a CLI direto (`npm run tauri build`), em vez do `tauri-action`, e um script testado (`scripts/latest-json.mjs`) monta o `latest.json` no mesmo formato do que o `tauri-action` publica hoje (versão, notas, data, `platforms.windows-x86_64.{signature,url}`, com o NSIS preferido). O teste compara com um `latest.json` real de uma versão anterior, guardado como fixture.

## R4. Privacidade no instalador

**Decisão**: `bundle.licenseFile` do Tauri apontando para `src-tauri/windows/instalador-aviso.txt`, com o resumo da privacidade e a licença MIT. O NSIS do Tauri mostra esse texto numa tela antes da instalação.

**A confirmar no CI**: se o gancho atual (`SetAutoClose` no pós-instalação) não pula a tela. Ele age só depois da cópia dos arquivos, então não deve.

**Alternativa**: mostrar o texto na tela final, mas aí o usuário só vê depois de instalar.

## R5. Lista de regras da SignPath (o que depende do projeto)

| Regra | Situação | Onde |
|---|---|---|
| Licença OSI, sem licença comercial dupla | Cumpre (MIT) | LICENSE |
| Sem componente proprietário | Cumpre | dependências abertas |
| Build automatizado e verificável | Cumpre | GitHub Actions |
| Já lançado na forma a assinar | Cumpre (instalador NSIS no GitHub Releases) | releases |
| Aprovação manual de cada versão | Entrega 2 | política na SignPath; o Rodrigo aprova |
| Nome do produto = projeto, versão consistente | Cumpre ("AI Notch"; `check-version`) | tauri.conf.json |
| MFA no GitHub e na SignPath | Passo do Rodrigo | contas |
| Papéis: autor, revisor, aprovador | Entrega 1 | README |
| "Code signing policy" na página inicial e na de download | Entrega 1 | README e texto da release |
| Frase "Free code signing provided by SignPath.io, certificate by SignPath Foundation" | Entrega 1 (em português e com a frase original em inglês, para não haver dúvida) | README |
| Política de privacidade, ou frase de que nada é enviado | Entrega 1 | PRIVACY.md |
| Envio não pedido pelo usuário: mostrar na instalação e permitir desligar | Entrega 1 | instalador e Configurações |
| Avisar antes de mudar configuração do sistema | Cumpre (o app não muda; a inicialização com o Windows é escolha do usuário, se existir) | — |
| Desinstalação | Cumpre | NSIS |
| Funcionalidade descrita na página de download | Entrega 1 | texto da release |

## R6. Opção de atualização

**Decisão**: campo `autoUpdate` opcional nas preferências; ausente vale ligado. O laço continua rodando, mas antes de cada consulta lê a preferência e, desligada, só espera o próximo intervalo sem chamar a rede. Ligar de novo faz uma verificação na hora.

**Por quê**: mantém a máquina de estados atual (spec 001) intacta e testável; quem atualiza de versão anterior continua com a busca ligada.

**Alternativa**: parar o laço e recriar ao ligar. Mais código de ciclo de vida, sem ganho.
