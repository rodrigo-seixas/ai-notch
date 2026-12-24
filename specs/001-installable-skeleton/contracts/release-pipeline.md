# Contrato: workflows de CI e release

## `ci.yml`

- **Gatilhos**: `pull_request` e `push` na `main`.
- **Runner**: `windows-latest`.
- **Passos que precisam passar**: `npm ci`; `cargo fmt --check`; `cargo clippy -- -D warnings`; `cargo test`; `node --test scripts/*.test.mjs .claude/hooks/*.test.mjs`; `npm run tauri build -- --config '{"bundle":{"createUpdaterArtifacts":false}}'` (PRs não recebem os segredos; sem esse override o build falharia por falta da chave privada). Nada é publicado.
- **Saída**: nenhuma publicação. O instalador fica como artefato do run para inspeção.

## `release.yml`

- **Gatilhos**: `push` de tag que case `v*.*.*`, ou o botão "Run workflow" (`workflow_dispatch`) com a versão sem o `v`. Pelo botão, o próprio run confere a versão, cria a tag `vX.Y.Z` na `main` (falha se ela já existir) e segue a publicação no mesmo run.
- **Runner**: `windows-latest`. **Permissões**: `contents: write`.
- **Pré-condições (falham o run sem publicar nada)**:
  1. `node scripts/check-version.mjs <tag>` confirma que a tag bate com `package.json`, `Cargo.toml` e `tauri.conf.json`.
  2. O segredo `TAURI_SIGNING_PRIVATE_KEY` não está vazio.
- **Publicação em rascunho**: `tauri-apps/tauri-action@v1` cria o release `AI Notch vX.Y.Z` como rascunho (`releaseDraft: true`) com instalador, `.sig` e `latest.json`.
- **Nome fixo**: sobe a cópia `AI-Notch-Setup.exe` no mesmo rascunho.
- **Tornar público**: só depois dos dois passos anteriores, `gh release edit vX.Y.Z --draft=false`. Se qualquer passo falhar, o rascunho fica parado e a versão anterior continua sendo a "latest".
- **Segredos**: a checagem de chave vazia não imprime o valor no log.
- **Resultado verificável**: `https://github.com/rodrigo-seixas/ai-notch/releases/latest/download/AI-Notch-Setup.exe` e `.../latest.json` respondem com a versão nova.

## `scripts/check-version.mjs`

- **Entrada**: a tag (`vX.Y.Z`) como argumento. Se `tauri.conf.json` tiver `"version": "../package.json"`, a referência é resolvida para a versão do `package.json` em vez de comparada como texto.
- **Saída**: código 0 se todas as versões batem; código 1 com mensagem em português listando cada arquivo e a versão encontrada, se não batem ou se a tag não é SemVer com `v`.
