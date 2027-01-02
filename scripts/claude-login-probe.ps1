# Sonda do login do Claude Code (investigação de 02/01/2027: o "!" do Claude
# volta todo dia depois de ligar o computador). Mostra só QUANDO o acesso do
# Claude Code vence, antes e depois de um comando oficial que não roda o
# modelo (`claude auth status`), para saber se esse comando renova o acesso.
# Não mostra token, chave nem e-mail: do arquivo de login, lê apenas o campo
# de validade (expiresAt), como o AI Notch já faz.
# Uso, no PowerShell: powershell -ExecutionPolicy Bypass -File .\claude-login-probe.ps1

$ErrorActionPreference = "Continue"

$dir = if ($env:CLAUDE_CONFIG_DIR) { $env:CLAUDE_CONFIG_DIR } else { Join-Path $env:USERPROFILE ".claude" }
$file = Join-Path $dir ".credentials.json"

function Expiry {
  if (-not (Test-Path $file)) { return "arquivo de login não encontrado em $dir" }
  try {
    $json = Get-Content -Raw -Path $file | ConvertFrom-Json
    $ms = $json.claudeAiOauth.expiresAt
    if ($null -eq $ms) { return "sem data de validade" }
    $when = [DateTimeOffset]::FromUnixTimeMilliseconds([int64]$ms).ToLocalTime()
    $left = [math]::Round(($when - [DateTimeOffset]::Now).TotalMinutes)
    $state = if ($left -le 0) { "VENCIDO há $(-$left) min" } else { "vale por mais $left min" }
    return "$($when.ToString('dd/MM HH:mm:ss')) ($state)"
  } catch { return "não foi possível ler a validade" }
}

function Run($exe, $arguments, $seconds) {
  $psi = New-Object System.Diagnostics.ProcessStartInfo
  $psi.FileName = $exe; $psi.Arguments = $arguments
  $psi.UseShellExecute = $false; $psi.CreateNoWindow = $true
  $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.RedirectStandardInput = $true
  $p = [System.Diagnostics.Process]::Start($psi)
  $p.StandardInput.Close()
  $o = $p.StandardOutput.ReadToEndAsync(); $e = $p.StandardError.ReadToEndAsync()
  if (-not $p.WaitForExit($seconds * 1000)) { try { $p.Kill() } catch {}; return @{ code = "tempo esgotado"; out = ""; err = "" } }
  return @{ code = $p.ExitCode; out = $o.Result; err = $e.Result }
}

Write-Host "== Sonda do login do Claude Code =="
Write-Host "Pasta: $dir"
$claude = Get-Command claude -ErrorAction SilentlyContinue
if ($claude) {
  $ver = Run $claude.Source "--version" 20
  Write-Host "Claude Code: $("$($ver.out)".Trim())"
} else {
  Write-Host "Claude Code: não encontrado no PATH"
}
Write-Host ""
Write-Host "1. Validade do acesso ANTES: $(Expiry)"

if ($claude) {
  Write-Host ""
  Write-Host "2. Rodando 'claude auth status' (não usa o modelo)..."
  $r = Run $claude.Source "auth status" 30
  Write-Host "   código de saída: $($r.code)"
  # Só os campos sem dado pessoal; e-mail e nome da organização ficam de fora.
  try {
    $s = $r.out | ConvertFrom-Json
    Write-Host "   authMethod: $($s.authMethod)"
    Write-Host "   loginExpiresAt: $($s.loginExpiresAt)"
    Write-Host "   subscriptionType: $($s.subscriptionType)"
  } catch {
    $text = ("$($r.out)`n$($r.err)" -replace '\S+@\S+', '<omitido>').Trim()
    Write-Host "   saída (e-mail omitido):"
    $text -split "`n" | Select-Object -First 8 | ForEach-Object { Write-Host "     $_" }
  }
  Start-Sleep -Seconds 2
  Write-Host ""
  Write-Host "3. Validade do acesso DEPOIS: $(Expiry)"
}

Write-Host ""
Write-Host "Mande um print desta janela. Se o horário do passo 3 for mais tarde"
Write-Host "que o do passo 1, esse comando renova o acesso e o AI Notch pode usá-lo."
