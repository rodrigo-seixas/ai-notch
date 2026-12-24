// Testes do hook de credenciais. Rodar com: node --test .claude/hooks/
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const hook = fileURLToPath(new URL("./block-credentials.mjs", import.meta.url));
const run = (tool_name, tool_input) =>
  spawnSync(process.execPath, [hook], { input: JSON.stringify({ tool_name, tool_input }), encoding: "utf8" });

const blocked = [
  ["Read", { file_path: "C:\\Users\\rodrigo\\.claude\\.credentials.json" }],
  ["Read", { file_path: "/home/r/.claude-work/.credentials.json" }],
  ["Read", { file_path: "C:\\Users\\rodrigo\\.codex\\auth.json" }],
  ["Read", { file_path: "~/.grok/auth.json" }],
  ["Read", { file_path: "C:\\Users\\rodrigo\\AppData\\Roaming\\GitHub CLI\\hosts.yml" }],
  ["Read", { file_path: "/home/r/.config/gh/hosts.yml" }],
  ["Bash", { command: "cat ~/.codex/auth.json" }],
  ["Bash", { command: "ls ~/.grok" }],
  ["Bash", { command: "Get-Content $env:USERPROFILE\\.claude\\.credentials.json" }],
  ["Bash", { command: "gh auth token" }],
  ["PowerShell", { command: "type %USERPROFILE%\\.codex\\auth.json" }],
  ["Glob", { path: "C:/Users/rodrigo/.codex", pattern: "*.json" }],
  ["Grep", { path: "/home/r/.grok", pattern: "key" }],
];

const allowed = [
  ["Read", { file_path: "tests/fixtures/claude/usage-ok.json" }],
  ["Read", { file_path: ".claude/settings.json" }],
  ["Read", { file_path: ".claude/hooks/block-credentials.mjs" }],
  ["Write", { file_path: "specs/003-claude-provider/spec.md", content: "Lê ~/.claude/.credentials.json e ~/.codex/auth.json" }],
  ["Edit", { file_path: "docs/plano-inicial.md", old_string: "a", new_string: "~/.grok/auth.json" }],
  ["Bash", { command: "npm test" }],
  ["Bash", { command: "gh api repos/rodrigo-seixas/ai-notch/pulls" }],
  ["Grep", { pattern: ".credentials.json", path: "src" }],
  ["WebFetch", { url: "https://example.com/.codex/auth.json" }],
];

for (const [tool, input] of blocked) {
  test(`bloqueia ${tool} ${JSON.stringify(input)}`, () => {
    const r = run(tool, input);
    assert.equal(r.status, 2);
    assert.match(r.stderr, /Bloqueado pelo hook de credenciais/);
  });
}

for (const [tool, input] of allowed) {
  test(`libera ${tool} ${JSON.stringify(input)}`, () => {
    assert.equal(run(tool, input).status, 0);
  });
}

test("entrada inválida não trava o trabalho", () => {
  const r = spawnSync(process.execPath, [hook], { input: "isto não é json", encoding: "utf8" });
  assert.equal(r.status, 0);
});
