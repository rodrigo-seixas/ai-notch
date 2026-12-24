# Modelo de Dados: Esqueleto instalável (walking skeleton)

Nenhum dado é persistido nesta feature. As entidades abaixo existem em memória no app ou como arquivos do release.

## Versão publicada (release no GitHub)

| Campo | Regra |
|---|---|
| `tag` | `vX.Y.Z` (SemVer). Igual à versão do `package.json`, do `Cargo.toml` e do `tauri.conf.json` (FR-017). |
| `name` | `AI Notch vX.Y.Z` |
| `assets` | instalador com o nome gerado pelo Tauri, sua assinatura `.sig`, `latest.json` e a cópia `AI-Notch-Setup.exe` |
| `draft` | criado como `true` pelo workflow e trocado para `false` só depois que todos os assets subiram (nunca existe um "latest" incompleto) |

## Informações de atualização (`latest.json`)

Contrato completo em [contracts/update-manifest.md](./contracts/update-manifest.md). Campos usados pelo app: `version`, `notes`, `pub_date`, `platforms.windows-x86_64.url`, `platforms.windows-x86_64.signature`.

## Chave de assinatura de atualizações

| Parte | Onde fica |
|---|---|
| Pública | `src-tauri/tauri.conf.json` → `plugins.updater.pubkey` (versionada) |
| Privada + senha | segredos `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` no GitHub, e cópia de segurança com o Rodrigo. Nunca no repositório. |

## Estado da atualização (em memória, `update.rs`)

```text
                ┌──────────── falha de rede/HTTP (silenciosa) ─────────────┐
                ▼                                                          │
  Idle ──(ao abrir / a cada 6h)──▶ Checking ──(sem versão maior)──▶ Idle    │
                                     │  └──────────────────────────────────┘
                                     └─(versão maior encontrada)──▶ Available(v)
  Available(v) ──(clique "Atualizar para v")──▶ Downloading(v)
  Downloading(v) ──(ok, assinatura válida)──▶ Installing(v) ──▶ [app encerra e reabre em v]
  Downloading(v) ──(falha de download, assinatura ou timeout)──▶ Failed(v, motivo)
  Failed(v, motivo) ──(clique "Atualizar para v")──▶ Downloading(v)
```

Agendamento (valores injetáveis para teste): verificação ao abrir; próxima em 6 horas após uma verificação bem-sucedida; em 15 minutos após uma verificação que falhou. Tempo limite: 30 segundos para a verificação, 10 minutos para o download.

| Estado | Menu da bandeja | Notificação |
|---|---|---|
| `Idle`, `Checking` | sem item de atualização | nenhuma |
| `Available(v)` | "Atualizar para vX.Y.Z" habilitado | uma vez, ao entrar no estado |
| `Downloading(v)`, `Installing(v)` | "Atualizando para vX.Y.Z…" desabilitado | nenhuma |
| `Failed(v, motivo)` | "Atualizar para vX.Y.Z" habilitado (tentar de novo baixa direto) | "Não foi possível atualizar para vX.Y.Z" |

Regras:
- Uma verificação nunca roda em paralelo a outra nem durante `Downloading`/`Installing`.
- Uma versão igual ou menor que a instalada nunca leva a `Available` (FR-013).
- Falha durante `Checking` (rede, HTTP 404, `latest.json` malformado, timeout) volta a `Idle` sem notificar (FR-012) e agenda nova tentativa em 15 minutos.
- Em `Available(v)` ou `Failed(v)`, a verificação periódica roda sem sair do estado nem esconder o item: se achar uma versão maior que `v`, troca o alvo e notifica de novo; se achar `v` ou falhar, não faz nada visível.
- A comparação de versão usada para decidir `Available` é a mesma função passada ao plugin (`version_comparator`), para que o teste cubra o comportamento real.
- Se o usuário escolher "Sair" em `Downloading`, o app encerra e o estado se perde; a próxima abertura recomeça em `Idle`.
