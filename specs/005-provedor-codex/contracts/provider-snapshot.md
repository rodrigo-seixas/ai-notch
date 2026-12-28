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
| `get_provider_snapshots` | comando → `ProviderSnapshot[]` (sempre os dois, na ordem Claude, Codex; antes da primeira tentativa, `status: none` com `noneReason: null`) | `notch`, `settings` | estado ao abrir; substitui `get_provider_snapshot` |
| `provider://changed` | evento (payload `ProviderSnapshot`) | `notch`, `settings` | a cada mudança de um provedor; o frontend troca só o retrato daquele `provider` |

`SettingsView` troca `claude` por `providers: ProviderSnapshot[]`.

## Textos do Codex (frontend, `usageText.ts`)

| Situação | Card (rodapé) | Configurações |
|---|---|---|
| `ok` | `Lido há {idade}` · `{plano}` | `Codex: conectado, lido há {idade}` |
| `stale` | `Dado de {idade} atrás: não consegui atualizar` | `Codex: dado antigo ({idade})` |
| `needsAuth` | com leitura: `Lido há {idade}. Entre no Codex para atualizar.`; sem: `Entre no Codex para ver seu consumo aqui.` | `Codex: login necessário`; com leitura, `Codex: login necessário (dado de {idade})` |
| `backoff` | `O Codex pediu para esperar. Nova tentativa às {HH:MM}.` | `Codex: aguardando (até {HH:MM})` |
| antes da primeira leitura | (sem seção) | `Codex: lendo...` |
| `error` | `Não consegui ler o consumo do Codex. Nova tentativa em {min} min.` | `Codex: sem dados` |
| `none / notInstalled` | `Codex: não instalado. Instale o Codex CLI para ver o consumo aqui.` | `Codex: não instalado` |
| `none / nothingMeasured` | `O Codex não informou nenhum limite para esta conta.` | `Codex: sem medição` |

Os textos do Claude não mudam. Acessibilidade: "!" do Codex com `aria-label` "Login do Codex necessário"; com os dois provedores no notch, anel "Codex, {janela}: {n}% usado" e barras do card "Codex, {janela}"; só com o Claude, os rótulos ficam como na v0.3.1.
