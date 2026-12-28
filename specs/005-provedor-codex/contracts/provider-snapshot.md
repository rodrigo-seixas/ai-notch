# Contrato: retrato com vários provedores (muda o da spec 003)

Base: [contrato da spec 003](../../003-provedor-claude/contracts/provider-snapshot.md). Diferenças:

```ts
interface ProviderSnapshot {
  provider: "claude" | "codex";
  noneReason: "notConnected" | "nothingMeasured" | "notInstalled" | null;
  // demais campos iguais aos da spec 003 (v0.3.1)
}
```

| Nome | Tipo | Janela | Uso |
|---|---|---|---|
| `get_provider_snapshots` | comando → `ProviderSnapshot[]` (só os que já tentaram ler, na ordem Claude, Codex) | `notch`, `settings` | estado ao abrir; substitui `get_provider_snapshot` |
| `provider://changed` | evento (payload `ProviderSnapshot`) | `notch`, `settings` | a cada mudança de um provedor; o frontend troca só o retrato daquele `provider` |

`SettingsView` troca `claude` por `providers: ProviderSnapshot[]`.

## Textos do Codex (frontend, `usageText.ts`)

| Situação | Card (rodapé) | Configurações |
|---|---|---|
| `ok` | `Lido há {idade}` · `{plano}` | `Codex: conectado, lido há {idade}` |
| `stale` | `Dado de {idade} atrás: não consegui atualizar` | `Codex: dado antigo ({idade})` |
| `needsAuth` | com leitura: `Lido há {idade}. Entre no Codex para atualizar.`; sem: `Entre no Codex para ver seu consumo aqui.` | `Codex: login necessário` |
| `backoff` | `O Codex pediu para esperar.` | `Codex: aguardando` |
| `error` | `Não consegui ler o consumo do Codex. Nova tentativa em {min} min.` | `Codex: sem dados` |
| `none / notInstalled` | `Instale o Codex CLI para ver o consumo aqui.` | `Codex: não instalado` |
| `none / nothingMeasured` | `O Codex não informou nenhum limite para esta conta.` | `Codex: sem medição` |

Os textos do Claude não mudam.
