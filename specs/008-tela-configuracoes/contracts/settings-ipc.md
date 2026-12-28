# Contrato: comandos novos da tela de Configurações

## `SettingsView`

Campo novo: `scale: number` (escala exata, 0,5 a 2).

## `set_scale_exact`

- Entrada: `{ scale: number }`. Fora de 0,5–2 é limitado.
- Efeito: aplica e salva o tamanho, como `change_size`.
- Saída: `SettingsView`.

## `open_policy_link`

- Entrada: `{ kind: "privacy" | "signing" }`. Outro valor: erro, nada abre.
- Efeito: abre no navegador padrão
  - `privacy`: `https://github.com/rodrigo-seixas/ai-notch/blob/main/PRIVACY.md`
  - `signing`: `https://github.com/rodrigo-seixas/ai-notch#política-de-assinatura-de-código`
- Saída: nada.

## Janela

- Tamanho 720×520, `resizable(false)`.
- Permissões novas na capacidade `settings`: `allow-set-scale-exact`, `allow-open-policy-link`, `core:window:allow-close`, `core:window:allow-destroy`.
