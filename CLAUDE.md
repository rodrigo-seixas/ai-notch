# AI Notch

App para Windows que mostra, num notch na borda da tela, quanto da cota de cada assistente de IA (Claude, Codex, Copilot, Grok) já foi usado e quando ela reinicia. Projeto de estudo e de portfólio do Rodrigo, construído do zero com Spec-Driven Development. O CodeNotch (github.com/vinzdg/codenotch) é só referência de comportamento: não copie código de lá.

Idioma: **toda a documentação é em português (Brasil), sem exceção**: specs, plans, tasks, checklists, research, contratos, quickstart, README, constituição, comentários de documentação, mensagens de commit, descrições de PR e conversas. Isso inclui os títulos de seção que as skills do Spec Kit geram (por exemplo, use "Esclarecimentos" e "Sessão AAAA-MM-DD" em vez de "Clarifications" e "Session"). Os modelos em português ficam em `.specify/templates/overrides/` e têm prioridade sobre os modelos padrão. Ficam em inglês apenas o código, os nomes de variáveis, os identificadores e os nomes próprios de ferramentas.

## Fonte da verdade

- Princípios e gates: `.specify/memory/constitution.md`. Ela prevalece sobre este arquivo.
- Plano do projeto, stack e MVP: `docs/plano-inicial.md`.
- Specs: `specs/NNN-nome/` (spec.md, plan.md, tasks.md), criadas pelo Spec Kit.

## Stack (decidida)

- Tauri 2, frontend em React + TypeScript, backend em Rust mantido fino.
- Alvo: Windows 10/11. Instalador NSIS por usuário, auto-update pelo plugin do Tauri, releases no GitHub Releases via GitHub Actions.
- Identificador do app: `com.rodrigoseixas.ainotch`. Versão: `package.json` é a fonte; `src-tauri/Cargo.toml` repete o número.

## Comandos

- Instalar dependências: `npm ci`
- Build do frontend (necessário antes de compilar o Rust): `npm run build`
- Rodar em desenvolvimento: `npm run tauri dev`
- Gerar o instalador: `npm run tauri build` (sem a chave do updater, use `-- --config '{"bundle":{"createUpdaterArtifacts":false}}'`)
- Rust, dentro de `src-tauri/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- Testes do Node (scripts e hooks): `npm run test:node`
- Testes do frontend (Vitest, jsdom): `npm test`
- Ícones: `npm run tauri icon app-icon.png` (apague as pastas `android/` e `ios/` geradas; o alvo é só Windows)
- Conferir versão antes de publicar: `node scripts/check-version.mjs vX.Y.Z`
- Publicar uma versão: subir a versão em `package.json` e `src-tauri/Cargo.toml` (e os lockfiles) num PR; depois do merge, aba Actions → Release → Run workflow com `X.Y.Z` (ou push da tag `vX.Y.Z`). O ambiente de nuvem do Claude não consegue criar tags: quem aperta o botão é o Rodrigo.
- No Linux (ambiente de nuvem), o `cargo clippy`/`cargo test` precisa de `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev` e `librsvg2-dev`; o instalador só é gerado no CI do Windows (artefato `instalador-nsis`).

## Chave do updater

- A chave privada e a senha ficam só com o Rodrigo e nos segredos `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. A pública está em `src-tauri/tauri.conf.json` → `plugins.updater.pubkey`.
- Trocar a chave quebra a atualização de quem já instalou: só com uma spec própria.

## Fluxo de trabalho

1. Toda feature começa pelo Spec Kit: `/speckit-specify` → `/speckit-clarify` (opcional) → `/speckit-plan` → `/speckit-tasks` → `/speckit-implement`.
2. Para um provedor novo, rode `/spec-provider <nome>` antes do `/speckit-specify`.
3. Depois de `/speckit-tasks` e antes de abrir PR, peça uma revisão ao subagente `qa-engineer`.
4. Mudança que toca credenciais passa por `/security-review` antes do PR.
5. Nada vai direto para a `main`: trabalhe numa branch e abra PR. A `main` é protegida.
6. Uma task só está concluída quando o critério de aceitação dela tem teste passando.

## Credenciais: regras que não se negociam

- Nunca leia os arquivos reais de credencial (`~/.claude/.credentials.json`, `~/.codex/`, `~/.grok/`, `hosts.yml` do GitHub CLI) nem rode `gh auth token`. O hook `.claude/hooks/block-credentials.mjs` bloqueia isso; não tente contorná-lo.
- Trabalhe só com fixtures sintéticas em `tests/fixtures/<provedor>/`. Não dê a elas os mesmos nomes dos arquivos reais (use `credentials.sample.json`, não `.credentials.json`).
- O código do app só lê esses arquivos, nunca escreve; manda o token só para o endpoint oficial do provedor; e nunca põe token, chave ou e-mail em log, erro ou interface.

## Harness

- `.claude/settings.json`: hooks do projeto.
- `.claude/hooks/`: scripts dos hooks e seus testes. Rode `node --test .claude/hooks/*.test.mjs` depois de mudar um hook.
- `.claude/agents/qa-engineer.md`: subagente de QA.
- `.claude/skills/spec-provider/`: skill para preparar a spec de um provedor.
- `.claude/skills/speckit-*`: skills do Spec Kit (geradas pelo `specify init`; não edite à mão, atualize pelo Specify CLI).
