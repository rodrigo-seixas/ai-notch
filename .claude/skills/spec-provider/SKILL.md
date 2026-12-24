---
name: spec-provider
description: Prepara a spec de um novo provedor de consumo (Claude, Codex, Copilot, Grok etc.) no AI Notch, levantando credencial, endpoint, formato de resposta, estados de erro e fixtures antes do /speckit-specify. Use quando for adicionar ou refazer o leitor de um provedor.
disable-model-invocation: true
argument-hint: "[nome do provedor]"
---

# Preparar a spec de um provedor: $ARGUMENTS

Um leitor de provedor é a parte mais frágil do AI Notch: quase todos usam endpoints internos que mudam sem aviso. Esta skill garante que a spec responda às perguntas certas antes de qualquer código. Ela não substitui o Spec Kit: ela produz o insumo para o `/speckit-specify`.

## Passo 1: levantar os fatos

Pesquise na documentação oficial do provedor, no código aberto do CLI dele e no CodeNotch (github.com/vinzdg/codenotch, pasta `windows/`, só como referência de comportamento, sem copiar código). Se a pesquisa for longa, faça-a num subagente e traga só o resumo.

**Nunca leia o arquivo de credencial real da sua máquina.** O hook do projeto bloqueia isso. Descreva o formato a partir da documentação ou do código do CLI.

Responda, com a fonte de cada resposta:

1. **Credencial:** qual arquivo ou serviço guarda o login (caminho no Windows), qual o formato, quais campos importam, quanto tempo o token dura e quem o renova.
2. **Emissor:** o arquivo pode ter tokens de outra origem? Como distinguir o token certo?
3. **Endpoint:** URL, método, cabeçalhos. É oficial e documentado ou interno?
4. **Resposta:** formato de exemplo (sintético), quais janelas de limite existem (5h, semanal, mensal, créditos), como vem o percentual e a data de reset.
5. **Limites de uso:** rate limit conhecido, `Retry-After`, intervalo mínimo seguro de polling.
6. **Termos de uso:** algum risco em ler esse endpoint?

## Passo 2: montar a descrição para o Spec Kit

Escreva um texto curto para o `/speckit-specify` com:

- **Problema:** o que o usuário não consegue ver hoje.
- **Histórias:** no mínimo "ver o consumo no anel" e "entender quando o dado está velho ou a sessão expirou".
- **Critérios de aceitação**, sempre incluindo os estados obrigatórios da constituição: `ok`, `stale`, `needsAuth`, `backoff`, `error` e `none`, além de 401/403, 429 com `Retry-After`, falha de rede, token expirado e resposta sem nada medido.
- **Fora de escopo:** o que este provedor não vai mostrar agora.

## Passo 3: listar as fixtures

Liste os arquivos de fixture que a feature vai precisar em `tests/fixtures/<provedor>/`, todos com valores sintéticos. Não use nomes de arquivo iguais aos reais (por exemplo, use `credentials.sample.json`, não `.credentials.json`), para não esbarrar no hook.

## Passo 4: entregar

Mostre ao Rodrigo os fatos do passo 1 (com o que é fato e o que é hipótese separados), a descrição do passo 2 e a lista do passo 3. Pergunte se pode seguir com `/speckit-specify`. Não crie a spec sem esse ok.
