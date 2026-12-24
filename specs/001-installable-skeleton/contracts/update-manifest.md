# Contrato: `latest.json` (informações de atualização)

**URL fixa consultada pelo app**: `https://github.com/rodrigo-seixas/ai-notch/releases/latest/download/latest.json`

Gerado pelo `tauri-action` a cada release. Formato esperado pelo plugin de updater do Tauri 2:

```json
{
  "version": "0.1.1",
  "notes": "Texto das notas da versão",
  "pub_date": "2026-12-26T12:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "url": "https://github.com/rodrigo-seixas/ai-notch/releases/download/v0.1.1/<instalador NSIS>",
      "signature": "<conteúdo do arquivo .sig, não um caminho>"
    }
  }
}
```

Regras:
- `version` em SemVer, igual à tag sem o `v`.
- `platforms.windows-x86_64` aponta para o instalador NSIS (`updaterJsonPreferNsis: true`).
- O app valida o arquivo inteiro antes de comparar versões; um arquivo malformado é tratado como falha de verificação (silenciosa).
- A assinatura é verificada com a chave pública embutida antes de instalar; se não bater, estado `Failed` (FR-011).
