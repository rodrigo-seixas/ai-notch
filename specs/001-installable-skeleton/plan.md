# Plano de Implementação: Esqueleto instalável (walking skeleton)

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

**Nota**: este documento é preenchido pelo comando `/speckit-plan`.

## Resumo

Criar o projeto Tauri 2 do AI Notch como um app só de bandeja (sem janela), com instância única, item "Sair" e tooltip com a versão, distribuído por instalador NSIS por usuário. A atualização usa o plugin oficial de updater do Tauri, com pacotes assinados pela chave do projeto e informações de atualização (`latest.json`) servidas pelo GitHub Releases. A lógica de bandeja e atualização fica em Rust, porque não há janela nesta feature para rodar o frontend; o frontend React + TypeScript é criado agora mas só ganha tela na spec 002. Dois workflows do GitHub Actions: CI em todo PR (build e testes) e release disparado por tag `vX.Y.Z`. Detalhes e fontes em [research.md](./research.md).

## Contexto Técnico

**Linguagem/Versão**: Rust estável (edição 2024, padrão do `create-tauri-app`) no backend; TypeScript 5 + React 19 no frontend (sem tela nesta feature); Node.js LTS para tooling.

**Dependências principais**: Tauri 2 com a feature `tray-icon`; plugins oficiais `tauri-plugin-single-instance`, `tauri-plugin-updater`, `tauri-plugin-notification`; Vite como bundler do frontend; `tauri-apps/tauri-action@v1` no GitHub Actions.

**Armazenamento**: N/A. Nenhum estado persistido nesta feature.

**Testes**: `cargo test` para a lógica de atualização e de bandeja (funções puras e máquina de estados); `node --test` para o script de checagem de versão; validação manual de ponta a ponta pelo [quickstart.md](./quickstart.md) (instalar, atualizar), porque instalador, bandeja e SmartScreen não têm automação razoável nesta fase.

**Plataforma alvo**: Windows 10 e 11, x86_64.

**Tipo de projeto**: app desktop.

**Metas de desempenho**: aviso de versão nova em até 1 minuto após abrir; atualização aplicada em menos de 1 minuto.

**Restrições**: instalador < 15 MB; < 50 MB de memória parado na bandeja; instalação sem administrador; release sem passo manual em < 30 minutos.

**Escala/Escopo**: um usuário, um app de bandeja, dois workflows de CI. Sem telas.

## Verificação da Constituição

*GATE: precisa passar antes da pesquisa da Fase 0 e ser reavaliado depois do design da Fase 1.*

| Princípio / gate | Situação | Como o plano atende |
|---|---|---|
| I. Credenciais só leitura | ✅ Não se aplica | Nenhuma credencial de terceiros é lida. A chave privada do updater é do projeto e fica só como segredo do GitHub Actions (FR-018); `*.key` já está no `.gitignore`. |
| II. Fixtures antes da integração | ✅ | Sem provedores. A lógica de atualização é testada com respostas sintéticas do updater (mock da checagem) antes do teste real com o GitHub Releases. |
| III. Honestidade do dado | ✅ | Falha de verificação não vira "sem atualização" mentiroso para o usuário: é silenciosa e repetida; falha de download/assinatura é informada (FR-012). |
| IV. Leveza e simplicidade | ✅ | Só plugins oficiais. Nenhuma dependência de terceiros fora do ecossistema Tauri. Sem janela nesta feature. |
| V. Qualidade | ✅ | Cada critério de aceitação mapeado para teste automatizado ou passo do quickstart; revisão do `qa-engineer` antes do PR. Acessibilidade: o menu da bandeja é nativo do Windows (leitor de tela e teclado funcionam por padrão). |
| VI. Rastreabilidade | ✅ | Métricas da feature registradas no fim da implementação: tamanho do instalador, memória parada, tempo da tag ao release, tempo da atualização. |
| Restrição: stack Tauri 2 + React/TS + Rust | ✅ | Seguida. |
| Restrição: NSIS por usuário, updater oficial, GitHub Releases | ✅ | Seguida. |
| Restrição: sem assinatura de código | ✅ | Seguida; README documenta o SmartScreen. |
| Gate: nada direto na `main` | ✅ | Trabalho em branch com PR; o workflow de release só roda em tag. |

**Re-check pós-design**: ✅ sem violações. Uma observação sobre o princípio IV: a lógica de bandeja e atualização fica em Rust (e não no frontend, como a constituição sugere para lógica de apresentação) porque um app só de bandeja não tem webview rodando. É a forma mais simples de atender a feature e está registrada em research.md (R2).

## Estrutura do Projeto

### Documentação (desta feature)

```text
specs/001-installable-skeleton/
├── plan.md              # Este arquivo
├── research.md          # Fase 0: decisões e fontes
├── data-model.md        # Fase 1: entidades e máquina de estados da atualização
├── quickstart.md        # Fase 1: roteiro de validação de ponta a ponta
├── contracts/
│   ├── tray-menu.md        # Contrato de interface da bandeja
│   ├── update-manifest.md  # Contrato do latest.json servido no GitHub Releases
│   └── release-pipeline.md # Contrato dos workflows de CI e release
├── checklists/
│   └── requirements.md
└── tasks.md             # Fase 2 (/speckit-tasks)
```

### Código-fonte (raiz do repositório)

```text
package.json             # Versão do app (fonte da verdade), scripts npm, deps do frontend
index.html
vite.config.ts
tsconfig.json
src/                     # Frontend React + TypeScript (placeholder; sem janela nesta feature)
└── main.tsx

src-tauri/
├── Cargo.toml           # Mesma versão do package.json
├── tauri.conf.json      # productName, identifier, version, bundle NSIS, updater (pubkey, endpoints)
├── build.rs
├── capabilities/
│   └── default.json     # Permissões dos plugins
├── icons/
└── src/
    ├── main.rs          # Ponto de entrada (chama lib::run)
    ├── lib.rs           # Monta o app: single-instance primeiro, depois tray, updater, notification
    ├── tray.rs          # Menu e tooltip da bandeja (contracts/tray-menu.md)
    └── update.rs        # Máquina de estados da atualização e laço de verificação (data-model.md)

scripts/
├── check-version.mjs        # Compara tag x package.json x Cargo.toml x tauri.conf.json
└── check-version.test.mjs   # Testes com node --test

.github/workflows/
├── ci.yml               # Em todo PR: lint, testes Rust e Node, build do instalador sem publicar
└── release.yml          # Em tag vX.Y.Z: checa versão, gera e publica o release com latest.json

README.md                # Instalação, SmartScreen, fixar ícone na bandeja (FR-019)
```

**Decisão de estrutura**: estrutura padrão de um projeto Tauri 2 criado pelo `create-tauri-app` (frontend na raiz, backend em `src-tauri/`), mais `scripts/` para o tooling de release e `.github/workflows/`. A lógica nova fica em dois módulos Rust pequenos (`tray.rs` e `update.rs`) para que a próxima spec possa reaproveitá-los.

## Controle de Complexidade

Nenhuma violação da constituição a justificar.
