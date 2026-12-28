# Modelo de dados: Instalador assinado pela SignPath

## Preferências (`preferences.json`)

| Campo | Tipo | Padrão | Regra |
|---|---|---|---|
| `autoUpdate` | booleano, opcional | ausente = ligado | Lido com tolerância: valor que não é booleano vira ausente. Gravado só quando o usuário muda a opção. |

Transições: ligado → desligado (o laço deixa de consultar no próximo ciclo); desligado → ligado (uma verificação na hora e o laço volta ao intervalo normal).

## Pedido de assinatura (só no CI, entrega 2)

| Campo | Origem |
|---|---|
| Artefato | instalador enviado por `upload-artifact` no mesmo run |
| Estado | aguardando aprovação → aprovado (baixa o assinado) ou recusado/expirado (o run falha sem publicar) |
| Versão | a da tag, conferida pelo `check-version` |

## `latest.json` (entrega 2)

Mesmo formato do publicado hoje pelo `tauri-action`: `version`, `notes`, `pub_date`, `platforms["windows-x86_64"].signature` (conteúdo do `.sig` gerado sobre o instalador assinado) e `platforms["windows-x86_64"].url` (o instalador da release).
