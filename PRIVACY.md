# Política de privacidade do AI Notch

_Vale a partir da versão 1.1.0. Atualizada em 02/01/2027 (desligar uma IA, Claude Code no WSL e tela cheia)._

O AI Notch roda só no seu computador. Ele não tem servidor próprio, não coleta estatísticas de uso e não manda nada para o autor do projeto.

## O que sai do seu computador, e por quê

| O quê | Para onde | Quando | Dá para desligar? |
|---|---|---|---|
| O login do Claude Code, para ler quanto da sua cota já foi usado | Só o endereço oficial da Anthropic (`api.anthropic.com`) | A cada leitura do consumo, enquanto o app está aberto | Sim: desmarque o Claude em Configurações → Provedores |
| Pedido de consumo do Codex | O app pede ao próprio Codex instalado no seu computador, que fala com a OpenAI como já faz no dia a dia. O AI Notch não lê nem envia o login do Codex | A cada leitura do consumo | Sim: desmarque o Codex em Configurações → Provedores |
| Pedido de consumo do Grok | O app pede ao próprio Grok Build instalado no seu computador, que fala com a xAI. O AI Notch não lê nem envia o login do Grok | A cada leitura do consumo | Sim: desmarque o Grok em Configurações → Provedores |
| Pedido de consumo do Copilot | O app pede ao próprio Copilot CLI instalado no seu computador, que fala com o GitHub. O AI Notch não lê nem envia o login do Copilot nem o do GitHub CLI | A cada leitura do consumo | Sim: desmarque o Copilot em Configurações → Provedores |
| Pedido de consumo do Gemini | O app pede ao próprio Antigravity CLI (`agy`) instalado no seu computador, que fala com o Google. O AI Notch não lê nem envia o login do Google | A cada leitura do consumo | Sim: desmarque o Gemini em Configurações → Provedores |
| Busca de versão nova | GitHub (`github.com`, que entrega o arquivo pelos servidores de download `*.githubusercontent.com`), arquivo público de versões do projeto | Ao abrir o app e de tempos em tempos | Sim: Configurações → **Procurar atualizações automaticamente** |
| Download da versão nova | Os mesmos servidores do GitHub | Só quando você clica em **Atualizar para…** | É você quem pede: basta não clicar |
| WebView2 da Microsoft, se o computador não tiver | O instalador baixa da Microsoft | Só na instalação, e só se faltar | Não: o app precisa dele para desenhar a tela |

## O que nunca sai

- Token, chave ou e-mail não aparecem em log, mensagem de erro ou tela, e não vão para nenhum lugar além do endereço oficial de cada IA.
- O AI Notch só lê o arquivo de login do Claude Code. Sem login no Windows, ele procura esse arquivo nas distribuições do WSL que já estão rodando, e nunca liga uma parada. No Codex, no Grok, no Copilot e no Gemini, nenhum arquivo de login é lido: o app pergunta o consumo ao próprio programa. Ele nunca escreve em arquivo de login e não contorna a segurança de nenhum programa.
- Desmarcar uma IA em Configurações → Provedores a tira do notch e para a leitura do consumo dela.
- Para sair da frente de um app em tela cheia, o AI Notch pergunta ao Windows a posição e o tipo da janela em uso. Ele não lê o título nem o conteúdo, e não guarda nada disso.

## O que muda no seu computador

- **Início com o Windows:** na primeira vez que abre, o AI Notch passa a iniciar junto com o Windows. Para desligar: Configurações do AI Notch → **Iniciar com o Windows**.
- **Claude Code no WSL:** quando o acesso vence, o app pede ao Claude Code da distribuição que o renove. Ele roda numa pasta vazia criada para isso, `~/.cache/ai-notch/claude-renew`.
- **Preferências:** se o arquivo de preferências estragar, o app volta aos padrões, e a busca de atualizações volta a ficar ligada. Elas ficam em `%APPDATA%\com.rodrigoseixas.ainotch\`. A desinstalação fica em Configurações do Windows → Aplicativos instalados.

## Dúvidas

Abra uma issue em [github.com/rodrigo-seixas/ai-notch](https://github.com/rodrigo-seixas/ai-notch/issues).
