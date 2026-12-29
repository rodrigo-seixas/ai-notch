# Guia de validação: Consumo do Grok no notch

## Aqui (Linux, sem conta real)

1. `cd src-tauri && cargo test grok` (Grok falso com todas as fixtures; inclui o teste que proíbe citar o login e o endereço interno).
2. `cargo test providers` (três provedores, um por vez, cada aviso antes do próximo começar).
3. `npm test -- grok` (terceiro anel, card, textos e Configurações).

## No Windows do Rodrigo (conta real)

1. Instale o AI Notch 0.12.0 do artefato `instalador-nsis` do CI.
2. Com o `grok` instalado e o login feito: em até 5 min aparece um terceiro anel com o ícone do Grok. O percentual e o reinício batem com o `/usage` dentro do `grok` (SC-001).
3. Configurações → Provedores: "Grok" com o ícone e "Conectado".
4. Opcional: `grok logout`, esperar a próxima leitura (até 5 min) e ver o "!" do Grok; depois `grok login` de novo.
