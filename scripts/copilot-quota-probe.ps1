# Sonda da cota do Copilot (pesquisa do provedor, 01/01/2027): pergunta ao
# `copilot --server --stdio` a cota (account.getQuota), pelo mesmo caminho que o
# AI Notch vai usar, e mostra a resposta para virar fixture sintética. Não lê o
# login do Copilot nem do gh: quem fala com o GitHub é o CLI, com o login dele.
# Textos com "@" (e-mail) e campos de conta são trocados por "<omitido>".
# Uso, no PowerShell: powershell -ExecutionPolicy Bypass -File .\copilot-quota-probe.ps1

$ErrorActionPreference = "Stop"
$cmd = Get-Command copilot -ErrorAction SilentlyContinue
if ($null -eq $cmd) { Write-Host "Copilot CLI não encontrado (copilot no PATH)." -ForegroundColor Yellow; exit 1 }
Write-Host ("Copilot CLI: " + (& $cmd.Source --version 2>$null | Select-Object -First 1))

$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $cmd.Source
$psi.Arguments = "--server --stdio"
$psi.UseShellExecute = $false
$psi.RedirectStandardInput = $true
$psi.RedirectStandardOutput = $true
$psi.RedirectStandardError = $true
$psi.CreateNoWindow = $true
$p = [System.Diagnostics.Process]::Start($psi)
$out = $p.StandardOutput.BaseStream
$utf8 = New-Object System.Text.UTF8Encoding($false)

function Send($obj) {
  $body = $utf8.GetBytes(($obj | ConvertTo-Json -Compress -Depth 10))
  $head = $utf8.GetBytes("Content-Length: $($body.Length)`r`n`r`n")
  $s = $p.StandardInput.BaseStream
  $s.Write($head, 0, $head.Length); $s.Write($body, 0, $body.Length); $s.Flush()
}

# Lê uma mensagem com cabeçalho Content-Length; $null se passar do prazo.
function Receive([datetime]$deadline) {
  $header = New-Object System.Collections.Generic.List[byte]
  $one = New-Object byte[] 1
  while ($true) {
    if ((Get-Date) -gt $deadline) { return $null }
    $t = $out.ReadAsync($one, 0, 1)
    if (-not $t.Wait(5000)) { continue }
    if ($t.Result -eq 0) { return $null }
    $header.Add($one[0])
    $text = $utf8.GetString($header.ToArray())
    if ($text.EndsWith("`r`n`r`n")) { break }
  }
  if ($text -notmatch "Content-Length:\s*(\d+)") { return $null }
  $len = [int]$Matches[1]; $buf = New-Object byte[] $len; $read = 0
  while ($read -lt $len) { $read += $out.Read($buf, $read, $len - $read) }
  return ($utf8.GetString($buf) | ConvertFrom-Json)
}

function Hide($v) {
  if ($v -is [string]) { if ($v -match "@") { return "<omitido>" } else { return $v } }
  if ($v -is [System.Management.Automation.PSCustomObject]) {
    foreach ($prop in $v.PSObject.Properties) {
      if ($prop.Name -match "email|login|user|token|org|account|name") { $prop.Value = "<omitido>" }
      else { $prop.Value = Hide $prop.Value }
    }
    return $v
  }
  if ($v -is [System.Array]) { return @($v | ForEach-Object { Hide $_ }) }
  return $v
}

$deadline = (Get-Date).AddSeconds(30)
Send @{ jsonrpc = "2.0"; id = 1; method = "ping"; params = @{} }
Send @{ jsonrpc = "2.0"; id = 2; method = "account.getQuota"; params = @{} }
while ($true) {
  $msg = Receive $deadline
  if ($null -eq $msg) { Write-Host "Sem resposta em 30 s." -ForegroundColor Yellow; break }
  if ($msg.id -eq 1) { Write-Host "ping: ok" -ForegroundColor Green }
  elseif ($msg.id -eq 2) {
    Write-Host "Resposta de account.getQuota (dados de conta omitidos):" -ForegroundColor Green
    (Hide $msg) | ConvertTo-Json -Depth 10
    break
  }
}
if (-not $p.HasExited) { $p.Kill() }
