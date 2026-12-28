# Plano de Implementação: Instalador assinado pela SignPath

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Nota**: toda a documentação do projeto é em português (Brasil).

## Resumo

A spec 007 prepara o AI Notch para a assinatura gratuita da SignPath Foundation e, depois da adesão, faz cada versão sair assinada. O trabalho vem em duas entregas.

- **Entrega 1 (versão 0.9.0, sem depender da SignPath): histórias 1 e 2.**
  - `PRIVACY.md` e seção "Política de assinatura de código" no README, com os papéis e a frase exigida pela SignPath.
  - Texto da release com a descrição do app e os links, gerado pelo fluxo de release.
  - Resumo da privacidade numa tela do instalador (página de licença do NSIS, com a licença MIT e o resumo; research.md R4).
  - Opção "Procurar atualizações automaticamente" nas Configurações, ligada por padrão. O laço de verificação lê a preferência antes de cada consulta. O app não tem botão de verificação manual; desligada a opção, a atualização é pelo download na página de releases.
- **Entrega 2 (depois da adesão aceita): história 3.**
  - O `release.yml` ganha um caminho assinado, ligado pela variável de repositório `SIGNPATH_ENABLED`. Sem ela, o fluxo continua igual ao de hoje (FR-009).
  - Caminho assinado: gerar o instalador no Windows do GitHub, enviar como artefato, pedir a assinatura pela ação oficial da SignPath, esperar a aprovação do Rodrigo, baixar o instalador assinado, gerar de novo a assinatura do updater sobre ele, montar o `latest.json` e só então publicar (research.md R1 a R3).
  - Só o instalador é assinado nesta spec. O executável dentro dele fica sem assinatura do Windows; assinar os dois pediria duas aprovações por versão (research.md R2).

## Contexto Técnico

**Linguagem/Versão**: Rust 2024 (backend), TypeScript 5 com React 19 (frontend), Node para scripts, YAML do GitHub Actions

**Dependências principais**: as que já estão no projeto (Tauri 2, `tauri-plugin-updater`, `tauri-action`). Entra a ação `signpath/github-action-submit-signing-request@v3` e o `actions/upload-artifact@v4`, só no caminho assinado. A CLI do Tauri (`tauri signer sign`) gera a assinatura do updater de novo.

**Armazenamento**: `preferences.json` com o campo novo `autoUpdate` (opcional; ausente vale ligado)

**Testes**:
- `cargo test`: preferência lida e gravada, padrão ligado para quem vem de versão anterior, laço que não consulta com a opção desligada (pela lógica pura de `Schedule`/`UpdateMachine`).
- Vitest: a opção nas Configurações.
- `node --test`: o script que monta o `latest.json` e o texto da release, com fixtures.
- Conferência do README, da release e do instalador pela lista de regras (research.md R5).
- Validação manual no Windows pelo quickstart; a entrega 2 só depois da adesão.

**Plataforma alvo**: Windows 10/11

**Tipo de projeto**: app desktop (Tauri) e fluxo de CI

**Metas de desempenho**: nenhuma nova; desligar a atualização não pode deixar trabalho em segundo plano rodando à toa.

**Restrições**:
- A chave do updater não muda (CLAUDE.md).
- Os segredos da SignPath ficam só nos segredos do GitHub; nenhum valor vai para log (FR-013).
- Na Fundação, todos os jobs até o pedido de assinatura rodam em máquinas do GitHub, e cada versão precisa de aprovação manual.

**Escala/Escopo**: um instalador por versão; um pedido de assinatura por versão.

## Verificação da Constituição

| Princípio | Como esta spec cumpre |
|---|---|
| I. Credenciais só leitura | Nada muda na leitura das credenciais das IAs. A política de privacidade descreve a regra que já vale: token só ao endpoint oficial. |
| II. Fixtures antes da integração | O `latest.json` e o texto da release são gerados por um script testado com fixtures; no PR 2, o caminho sem assinatura é conferido idêntico ao de hoje (variável desligada). |
| III. Honestidade do dado | O README diz que o certificado novo pode ainda gerar aviso; a privacidade diz exatamente o que sai do computador. |
| IV. Leveza | A opção desligada para o laço de verificação; nenhum processo novo. |
| V. Qualidade | Lista de regras da SignPath conferida item a item; teste de que nada consulta o servidor com a opção desligada. |
| VI. Rastreabilidade | Decisão e plano B registrados em docs/assinatura-instalador.md. |
| VII. Personalização | Não se aplica à aparência; a opção de atualização é uma preferência do usuário. |

Passa. Sem violações.

## Estrutura do Projeto

### Documentação (desta feature)

```text
specs/007-assinatura-signpath/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── release-assinado.md
│   └── preferencia-atualizacao.md
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Código-fonte (raiz do repositório)

```text
README.md                         # seção "Política de assinatura de código"; SmartScreen
PRIVACY.md                        # novo
src-tauri/
├── tauri.conf.json               # bundle.licenseFile para a tela do instalador
├── windows/instalador-aviso.txt  # novo: licença MIT + resumo da privacidade
└── src/
    ├── preferences.rs            # autoUpdate
    ├── update.rs                 # laço respeita a preferência
    └── settings_window.rs        # comando set_auto_update e campo na view
src/settings/                     # opção nas Configurações
scripts/
├── release-notes.mjs             # novo: texto da release
├── latest-json.mjs               # novo: latest.json a partir do instalador assinado
└── *.test.mjs
.github/workflows/release.yml     # texto da release; caminho assinado atrás de SIGNPATH_ENABLED
.signpath/                        # novo (entrega 2): configuração do artefato na SignPath, para referência
```

**Decisão de estrutura**: nenhuma pasta nova no app; os scripts novos seguem o padrão de `scripts/check-version.mjs`.

## Controle de Complexidade

Sem violações a justificar.
