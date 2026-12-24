#!/usr/bin/env node
// PreToolUse hook: impede que agentes leiam os arquivos REAIS de credencial
// de outras ferramentas durante o desenvolvimento (constituição, princípio I).
// O desenvolvimento usa só fixtures sintéticas em tests/fixtures/.
//
// Contrato do Claude Code: recebe o evento em JSON no stdin. Sair com código 2
// bloqueia a chamada e devolve o texto do stderr ao Claude. Código 0 libera.

import { readFileSync } from "node:fs";

// Cada regra recebe um caminho ou comando já normalizado (barras "/", minúsculas).
const RULES = [
  { name: "Claude Code (.credentials.json)", test: (s) => /\.credentials\.json/.test(s) },
  { name: "Codex (~/.codex)", test: (s) => /(^|[\/\s"'=~:])\.codex(\/|\s|$|["'*])/.test(s) },
  { name: "Grok CLI (~/.grok)", test: (s) => /(^|[\/\s"'=~:])\.grok(\/|\s|$|["'*])/.test(s) },
  { name: "GitHub CLI (hosts.yml)", test: (s) => /(\.config\/gh|github cli)\/hosts\.yml/.test(s) || /(^|\/)hosts\.yml/.test(s) && /(gh|github)/.test(s) },
  { name: "GitHub CLI (gh auth token)", test: (s) => /\bgh\s+auth\s+token\b/.test(s) },
];

// Só olhamos os campos que apontam para onde a ferramenta vai ler ou executar.
// O conteúdo escrito em Write/Edit NÃO é verificado, para que specs e docs possam
// citar esses caminhos.
function targets(toolName, input = {}) {
  switch (toolName) {
    case "Read":
    case "Write":
    case "Edit":
    case "MultiEdit":
      return [input.file_path];
    case "NotebookEdit":
      return [input.notebook_path];
    case "Glob":
      return [input.path, input.pattern];
    case "Grep":
      return [input.path, input.glob];
    case "Bash":
    case "PowerShell":
      return [input.command];
    default:
      return [];
  }
}

const normalize = (s) => String(s).replaceAll("\\", "/").toLowerCase();

function main() {
  let event;
  try {
    event = JSON.parse(readFileSync(0, "utf8"));
  } catch {
    process.exit(0); // entrada inesperada: não travar o trabalho por causa do hook
  }
  const values = targets(event.tool_name, event.tool_input).filter(Boolean).map(normalize);
  for (const value of values) {
    const hit = RULES.find((rule) => rule.test(value));
    if (hit) {
      process.stderr.write(
        `Bloqueado pelo hook de credenciais: esta chamada acessa a credencial real de ${hit.name}. ` +
          "Pela constituição do AI Notch (princípio I), o desenvolvimento usa só fixtures sintéticas em tests/fixtures/. " +
          "Use ou crie uma fixture em vez de ler o arquivo real.\n",
      );
      process.exit(2);
    }
  }
  process.exit(0);
}

main();
