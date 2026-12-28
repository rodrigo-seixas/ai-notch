# Contrato: comandos e estado da visibilidade

## Comandos novos

| Nome | Janela | Parâmetros | Resposta | Efeito |
|---|---|---|---|---|
| `set_revealed` | `notch` | `{ revealed: boolean }` | `NotchState` | abre a região inteira ou volta ao traço; no modo `always`, ignora `false` |
| `set_visibility_mode` | `settings` | `{ mode: "always" \| "hover" }` | `SettingsView` | salva; no `hover`, gruda na borda mais próxima |
| `set_effect` | `settings` | `{ effect: "none" \| "fade" \| "slide" }` | `SettingsView` | salva |
| `set_rest_opacity` | `settings` | `{ percent: number }` (30 a 100) | `SettingsView` | salva, arredondado a 10 |

Cada um entra no `build.rs` e na capability da sua janela, como os comandos da spec 002.

## `SettingsView` ganha

```ts
appearance: {
  mode: "always" | "hover";
  edge: "top" | "bottom" | "free";
  effect: "none" | "fade" | "slide";
  restOpacityPercent: number;
  lowContrast: boolean; // FR-017: texto (4,5:1) ou anel (3:1) abaixo do mínimo
}
```

## Textos das Configurações (seção "Aparência")

| Controle | Texto |
|---|---|
| Modo | "Sempre visível" / "Escondido, aparece ao passar o mouse" |
| Efeito | "Ao aparecer e sumir:" "Nenhum" / "Fade" / "Deslizar" |
| Opacidade | "Opacidade em repouso: {n}%" |
| Aviso | "Com essa opacidade, o consumo pode ficar difícil de ler." (ligado ao controle por `aria-describedby`, não só por cor) |
| Opacidade (leitor de tela) | `aria-valuetext` "60%" |
