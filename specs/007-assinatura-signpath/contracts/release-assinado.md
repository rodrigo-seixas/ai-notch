# Contrato: release com e sem assinatura

## Variáveis e segredos (cadastrados pelo Rodrigo)

| Nome | Tipo | Uso |
|---|---|---|
| `SIGNPATH_ENABLED` | variável de repositório | `true` liga o caminho assinado; ausente mantém o fluxo de hoje |
| `SIGNPATH_API_TOKEN` | segredo | token da SignPath |
| `SIGNPATH_ORGANIZATION_ID` | variável | id da organização |
| `SIGNPATH_PROJECT_SLUG` | variável | projeto na SignPath |
| `SIGNPATH_SIGNING_POLICY_SLUG` | variável | política com aprovação manual |

## Caminho sem assinatura (hoje)

Igual ao atual, só com o texto da release vindo de `scripts/release-notes.mjs`.

## Caminho assinado

1. Conferir versão e chave do updater (como hoje).
2. `npm run tauri build`.
3. `upload-artifact` do instalador (`archive: false`).
4. Ação da SignPath com `skip-decompress: true`, `wait-for-completion-timeout-in-seconds: 3600`, `output-artifact-directory: assinado/`.
5. `tauri signer sign` no instalador assinado → `.sig` novo.
6. `scripts/latest-json.mjs` → `latest.json`.
7. Criar o release em rascunho com o instalador assinado, o `.sig`, o `latest.json` e a cópia `AI-Notch-Setup.exe`.
8. Tornar público.

Qualquer falha antes do passo 8 deixa a versão em rascunho; nada vira "latest" pela metade.

## Texto da release

Gerado por `scripts/release-notes.mjs`: uma frase sobre o app, como instalar, o link para a "Política de assinatura de código" no README e para `PRIVACY.md`.
