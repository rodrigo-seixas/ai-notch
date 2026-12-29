# Sonda da cota do Grok (spec 012): pergunta ao `grok agent stdio` a cota,
# pelo mesmo caminho que o AI Notch vai usar, e mostra a resposta para virar
# fixture sintética. Não lê o login do Grok: quem fala com a xAI é o CLI.
# Textos com "@" (e-mail) e campos de conta são trocados por "<omitido>".
# Uso, no PowerShell: powershell -ExecutionPolicy Bypass -File .\grok-billing-probe.ps1

$ErrorActionPreference = "Stop"
$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = (Get-Command grok).Source
$psi.Arguments = "agent stdio"
$psi.UseShellExecute = $false
$psi.RedirectStandardInput = $true
$psi.RedirectStandardOutput = $true
$psi.RedirectStandardError = $true
$psi.CreateNoWindow = $true
$p = [System.Diagnostics.Process]::Start($psi)

function Send($obj) {
  $line = $obj | ConvertTo-Json -Compress -Depth 10
  $p.StandardInput.WriteLine($line)
  $p.StandardInput.Flush()
}

function Hide($v) {
  if ($v -is [string]) { if ($v -match "@") { return "<omitido>" } else { return $v } }
  if ($v -is [System.Management.Automation.PSCustomObject]) {
    foreach ($prop in $v.PSObject.Properties) {
      if ($prop.Name -match "email|user|team|account|id$|Id$|name") { $prop.Value = "<omitido>" }
      else { $prop.Value = Hide $prop.Value }
    }
    return $v
  }
  if ($v -is [System.Array]) { return @($v | ForEach-Object { Hide $_ }) }
  return $v
}

Send @{ jsonrpc = "2.0"; id = 1; method = "initialize"; params = @{ protocolVersion = 1; clientCapabilities = @{ fs = @{ readTextFile = $false; writeTextFile = $false }; terminal = $false } } }
$deadline = (Get-Date).AddSeconds(20)
$sent = $false
while ((Get-Date) -lt $deadline) {
  $task = $p.StandardOutput.ReadLineAsync()
  if (-not $task.Wait(5000)) { continue }
  $line = $task.Result
  if ($null -eq $line) { break }
  try { $msg = $line | ConvertFrom-Json } catch { continue }
  if ($msg.id -eq 1 -and -not $sent) {
    Write-Host "initialize: ok" -ForegroundColor Green
    Send @{ jsonrpc = "2.0"; id = 2; method = "_x.ai/billing"; params = @{} }
    $sent = $true
  } elseif ($msg.id -eq 2) {
    Write-Host "Resposta de _x.ai/billing (dados de conta omitidos):" -ForegroundColor Green
    (Hide $msg) | ConvertTo-Json -Depth 10
    break
  }
}
if (-not $p.HasExited) { $p.Kill() }
