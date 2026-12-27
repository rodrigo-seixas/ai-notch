# Contrato: retrato do provedor (Rust → frontend)

O frontend nunca recebe token, e-mail, conteúdo do arquivo de credencial nem identificador de conta.

## Tipo `ProviderSnapshot`

```ts
interface ProviderSnapshot {
  provider: "claude";
  status: "ok" | "stale" | "needsAuth" | "backoff" | "error" | "none";
  noneReason: "notConnected" | "nothingMeasured" | null;
  ring: { label: string; percent: number; expired: boolean } | null; // null: o notch não desenha anel
  windows: { id: string; label: string; percent: number; resetsAt: number | null; expired: boolean }[];
  plan: string | null;
  fetchedAt: number | null;   // ms desde 1970; idade calculada no frontend
  retryAt: number | null;     // em backoff
  nextAttemptAt: number | null;
}
```

`expired` (v0.3.1): o horário de reinício da janela já passou depois da leitura; o número antigo não vale e aparece "—". É calculado pelo Rust a cada retrato e nunca vem do servidor. Em `needsAuth`, o retrato traz a última leitura (anel, janelas, plano, `fetchedAt`) quando há uma guardada; sem leitura, `ring` é `null` e `windows` é vazio.

## Comando e evento

| Nome | Tipo | Janela | Uso |
|---|---|---|---|
| `get_provider_snapshot` | comando | `notch`, `settings` | estado atual ao abrir |
| `provider://changed` | evento (payload `ProviderSnapshot`) | `notch`, `settings` | a cada mudança de estado ou leitura nova |
| `set_card_open` | comando `{ open: boolean, height: number }` → `NotchState` (altura do card medida no frontend, px lógicos) | `notch` | amplia ou encolhe a janela para o card ([R5](../research.md#r5-card-de-detalhes-na-mesma-janela)) |

`NotchState` ganha `card: { x, y, width, height, side: "below" | "above" } | null`, em px lógicos dentro da janela; com o card aberto, `pill.x` e `pill.y` dizem onde a pílula fica na janela ampliada.

## Textos (frontend, `usageText.ts`)

| Situação | Notch | Card (rodapé) |
|---|---|---|
| `ok` | `{n}%` | `Lido há {idade}` · `{plano}` |
| `stale` | `{n}%` esmaecido | `Dado de {idade} atrás: não consegui atualizar` |
| `needsAuth` com leitura (v0.3.1) | ícone de alerta + último `{n}%` esmaecido (`—` depois do reinício) | `Lido há {idade}. Abra o Claude Code para atualizar.` |
| `needsAuth` sem leitura | ícone de alerta + `Login` | `Login do Claude expirado. Abra o Claude Code para entrar de novo.` |
| `backoff` | último `{n}%` esmaecido ou ícone de espera | `O Claude pediu para esperar. Nova tentativa às {HH:MM}.` |
| `error` | `Sem dados` | `Não consegui ler o consumo do Claude. Nova tentativa em {min} min.` |
| `none / notConnected` | `Claude não conectado` | `Entre no Claude Code para ver seu consumo aqui.` |
| `none / nothingMeasured` | `Sem medição` | `O Claude não informou nenhuma janela de limite para esta conta.` |

Reinício de uma janela: `reinicia em {X h Y min} (às {HH:MM})`; mais de 24 h: `reinicia {dia da semana} às {HH:MM}`; já passou: `reiniciando`; janela com `expired`: `reiniciou às {HH:MM}`; nulo: `reinício não informado`. Idade: `agora` (< 1 min), `{n} min`, `{n} h`, `{n} d` (a partir de 48 h).

Tela de Configurações: linha `Claude: conectado, lido há {idade}` / `Claude: dado antigo ({idade})` / `Claude: login expirado (dado de {idade})` (sem leitura: `Claude: login expirado`) / `Claude: aguardando (até {HH:MM})` / `Claude: sem dados` / `Claude: não conectado` / `Claude: sem medição`.
