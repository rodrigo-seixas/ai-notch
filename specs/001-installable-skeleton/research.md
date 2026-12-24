# Research: Esqueleto instalável (walking skeleton)

Fase 0 do plano. Cada item registra a decisão, o porquê e as alternativas. Fontes consultadas em 24/12/2026; números de versão e nomes de inputs devem ser reconferidos na implementação, porque o ecossistema Tauri muda rápido.

## R1. Estrutura inicial do projeto

- **Decision**: criar com `create-tauri-app` (template React + TypeScript, gerenciador npm), mantendo a estrutura padrão: frontend na raiz, backend em `src-tauri/`.
- **Rationale**: é o caminho documentado e o que os plugins e o `tauri-action` esperam. Reduz decisões de estrutura para quem está aprendendo Rust.
- **Alternatives considered**: projeto Rust puro sem frontend (descartado: a spec 002 precisa de webview para o notch, e recriar a estrutura depois custa mais); monorepo com `apps/` (descartado: complexidade sem ganho para um app só).

## R2. Onde ficam a bandeja e a atualização: Rust, não frontend

- **Decision**: o app não abre nenhuma janela nesta feature (`app.windows` vazio). Menu da bandeja, tooltip, verificação periódica e aplicação da atualização são feitos em Rust, com as APIs Rust do Tauri e do plugin de updater (`app.updater()?.check()`, `download_and_install`, `app.restart()`).
- **Rationale**: sem janela, não há webview rodando o código TypeScript. Criar uma janela escondida só para rodar a lógica de atualização seria mais complexo e gastaria memória (SC-006). A lógica é pequena e fica isolada em `update.rs`.
- **Alternatives considered**: janela oculta com a API JS (`check()` + `relaunch()`), descartada pelos motivos acima; ela volta a ser opção quando o notch existir.

## R3. Instância única

- **Decision**: plugin oficial `tauri-plugin-single-instance`, registrado como o primeiro plugin do builder. O callback da segunda instância não faz nada visível nesta feature (no futuro, mostrará o notch).
- **Rationale**: é o mecanismo oficial; a documentação pede registro antes dos demais plugins.
- **Alternatives considered**: mutex nomeado do Windows escrito à mão (descartado: reinventa o plugin).

## R4. Bandeja do sistema

- **Decision**: API de tray do núcleo do Tauri 2 (feature `tray-icon`), com menu nativo: item desabilitado com "AI Notch vX.Y.Z", item dinâmico "Atualizar para vX.Y.Z" (só quando houver versão nova), separador e "Sair". Tooltip "AI Notch vX.Y.Z" com a versão lida de `app.package_info().version`.
- **Rationale**: menu nativo do Windows já é acessível por teclado e leitor de tela (princípio V) e não exige webview.
- **Alternatives considered**: menu customizado em webview (descartado nesta feature: precisa de janela).

## R5. Atualização: plugin oficial, chave do projeto, GitHub Releases

- **Decision**:
  - Plugin `tauri-plugin-updater` com `bundle.createUpdaterArtifacts: true`.
  - Chave gerada com `npm run tauri signer generate -- -w ~/.tauri/ai-notch.key`. A chave pública vai em `plugins.updater.pubkey` (conteúdo, não caminho). A privada e a senha viram os segredos `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` no GitHub, e uma cópia de segurança fica com o Rodrigo fora do repositório.
  - Endpoint único: `https://github.com/rodrigo-seixas/ai-notch/releases/latest/download/latest.json`.
  - `plugins.updater.windows.installMode: "passive"` (mostra progresso, não pede interação).
  - Verificação ao abrir e a cada 6 horas (FR-008). A aplicação só acontece depois do clique em "Atualizar" (FR-010); o instalador encerra o app sozinho no Windows e o reabre ao fim.
  - No Windows, `download_and_install` encerra o app para rodar o instalador NSIS, que reabre o app ao terminar. Por isso não há `app.restart()` nem `tauri-plugin-process` nesta feature (revisão de QA). Se o instalador falhar depois que o app saiu, a versão anterior continua instalada e o usuário reabre pelo menu Iniciar (caso de borda na spec, passo manual no quickstart).
  - Tempo limite de 30 s na verificação e 10 min no download (FR-013a). Nova tentativa em 15 min após verificação falha.
- **Rationale**: o plugin verifica a assinatura antes de instalar (FR-011, SC-007) e lê um `latest.json` estático, que o GitHub Releases serve de graça. O repositório é público, então não há autenticação no download.
- **Alternatives considered**: servidor de update dinâmico (descartado: precisa de infraestrutura); atualização silenciosa sem confirmação (descartado na spec: reinicia o app sem aviso).
- **Risco registrado**: perder a chave privada impede atualizar quem já instalou. Mitigação: cópia de segurança fora do repositório, citada no quickstart.

## R6. Notificação do Windows

- **Decision**: plugin oficial `tauri-plugin-notification`, disparado em Rust quando a verificação encontra versão nova.
- **Rationale**: oficial e simples. Observação: em modo dev, o Windows pode mostrar a notificação com o nome do PowerShell; o nome correto só aparece no app instalado, que é onde o critério é validado.
- **Alternatives considered**: só o item no menu, sem notificação (descartado: a spec pede as duas coisas para o aviso ser percebido).

## R7. Instalador NSIS por usuário

- **Decision**: alvo de bundle `nsis` apenas, com `bundle.windows.nsis.installMode: "currentUser"` e WebView2 instalado pelo bootstrapper de download (padrão do Tauri).
- **Rationale**: atende FR-001 e FR-003 sem administrador, e mantém o instalador pequeno (SC-002), porque o WebView2 não vai embutido.
- **Alternatives considered**: MSI (descartado: instala por máquina e exige administrador); WebView2 embutido offline (descartado: instalador muito maior).

## R8. Pipeline de release

- **Decision**:
  - `release.yml` disparado por `push` de tags `v*.*.*`, em `windows-latest`, com `permissions: contents: write`.
  - Primeiro passo: `node scripts/check-version.mjs "$GITHUB_REF_NAME"`, que falha se a tag não bater com a versão do `package.json`, do `Cargo.toml` e do `tauri.conf.json` (FR-017).
  - Falha explícita se `TAURI_SIGNING_PRIVATE_KEY` estiver vazio (FR-017).
  - `tauri-apps/tauri-action@v1` com `tagName: v__VERSION__`, `releaseName: AI Notch v__VERSION__`, `releaseDraft: true`, `uploadUpdaterJson: true` e `updaterJsonPreferNsis: true`.
  - Depois: publicar uma cópia do instalador com nome fixo `AI-Notch-Setup.exe` no rascunho (`gh release upload --clobber`), para o link fixo do README (`releases/latest/download/AI-Notch-Setup.exe`, FR-016). O nome gerado pelo Tauri carrega a versão e não serve para link fixo.
  - Por último: `gh release edit vX.Y.Z --draft=false`. Assim a versão só vira "latest" completa (FR-015), e continua sem passo manual (SC-003). Antes, a ideia era `releaseDraft: false`, mas isso deixaria um "latest" sem o nome fixo se o upload falhasse (revisão de QA).
  - `ci.yml` em todo PR e push na `main`: `npm ci`, `cargo fmt --check`, `cargo clippy`, `cargo test`, `node --test`, e `tauri build` com `createUpdaterArtifacts` desligado por `--config`, porque PRs não recebem a chave privada.
- **Rationale**: a tag é o gatilho mais simples e explícito para "esta é uma versão". A checagem prévia impede publicar uma versão inconsistente que o updater interpretaria errado.
- **Alternatives considered**: release a partir de push numa branch `release` (exemplo da documentação; descartado porque a tag já carrega a versão); `releaseAssetNamePattern` do `tauri-action` para nome fixo (pode substituir o passo final; avaliar na implementação, porque também muda a URL no `latest.json`).

## R9. Versão: fonte da verdade

- **Decision**: a versão vive no `package.json`; `tauri.conf.json` aponta para ela com `"version": "../package.json"`; o `Cargo.toml` repete o número e o `check-version.mjs` garante que todos batem.
- **Rationale**: o Tauri aceita ler a versão do `package.json`; o `Cargo.toml` não, então a checagem automatizada cobre a duplicação.
- **Alternatives considered**: ferramenta de bump automático (descartado nesta feature: YAGNI).

## R10. Testes possíveis nesta feature

- **Decision**: testes automatizados para a lógica pura: máquina de estados da atualização (data-model.md), comparação de versão para "não oferecer versão menor ou igual", texto do tooltip e dos itens de menu, e o `check-version.mjs`. Instalação, bandeja real, SmartScreen, notificação e o ciclo de atualização são validados pelo [quickstart.md](./quickstart.md) numa máquina Windows real.
- **Rationale**: automatizar instalador e bandeja exigiria infraestrutura de UI no Windows desproporcional a um esqueleto. A constituição exige teste por critério; os critérios que dependem do sistema operacional são cobertos por passos verificáveis do quickstart, com resultado anotado no PR.
- **Alternatives considered**: WebDriver/UI Automation no CI do Windows (descartado nesta fase: custo alto, pouco valor sem janela).

## Fontes

- Tauri 2, plugin Updater: https://v2.tauri.app/plugin/updater/
- Tauri 2, GitHub Actions: https://v2.tauri.app/distribute/pipelines/github/
- tauri-action: https://github.com/tauri-apps/tauri-action
- Tauri 2, instalador Windows: https://v2.tauri.app/distribute/windows-installer/
