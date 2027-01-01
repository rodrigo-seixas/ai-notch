# Sonda da cota do Copilot (pesquisa do provedor, 01/01/2027): pergunta ao
# `copilot --headless --stdio` a cota (account.getQuota), pelo mesmo caminho que o
# AI Notch vai usar, e mostra a resposta para virar fixture sintética. Não lê o
# login do Copilot nem do gh: quem fala com o GitHub é o CLI, com o login dele.
# Textos com "@" (e-mail) e campos de conta são trocados por "<omitido>".
# Uso, no PowerShell: powershell -ExecutionPolicy Bypass -File .\copilot-quota-probe.ps1

$ErrorActionPreference = "Stop"
# O npm instala copilot.ps1 e copilot.cmd; o Process.Start só abre .exe ou .cmd.
$cmd = Get-Command copilot -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
if ($null -eq $cmd) { Write-Host "Copilot CLI não encontrado (copilot no PATH)." -ForegroundColor Yellow; exit 1 }
Write-Host "1/4 Copilot CLI: $($cmd.Source)"

$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $cmd.Source
$psi.Arguments = "--headless --no-auto-update --stdio"
$psi.UseShellExecute = $false
$psi.RedirectStandardInput = $true
$psi.RedirectStandardOutput = $true
$psi.RedirectStandardError = $true
$psi.CreateNoWindow = $true
$p = [System.Diagnostics.Process]::Start($psi)
$errTask = $p.StandardError.ReadToEndAsync()
Write-Host "2/4 Servidor iniciado (copilot --headless --no-auto-update --stdio)"
$out = $p.StandardOutput.BaseStream
$utf8 = New-Object System.Text.UTF8Encoding($false)

function Send($obj) {
  $body = $utf8.GetBytes(($obj | ConvertTo-Json -Compress -Depth 10))
  $head = $utf8.GetBytes("Content-Length: $($body.Length)`r`n`r`n")
  $s = $p.StandardInput.BaseStream
  $s.Write($head, 0, $head.Length); $s.Write($body, 0, $body.Length); $s.Flush()
}

# Uma leitura pendente por vez: reaproveita a mesma tarefa até ela terminar.
$script:pending = $null
function ReadByte([datetime]$deadline) {
  $one = New-Object byte[] 1
  while ((Get-Date) -lt $deadline) {
    if ($null -eq $script:pending) { $script:buf1 = New-Object byte[] 1; $script:pending = $out.ReadAsync($script:buf1, 0, 1) }
    if ($script:pending.Wait(1000)) {
      $n = $script:pending.Result; $script:pending = $null
      if ($n -eq 0) { return -1 }
      return [int]$script:buf1[0]
    }
  }
  return -2
}

# Lê uma mensagem com cabeçalho Content-Length; $null se passar do prazo.
function Receive([datetime]$deadline) {
  $header = New-Object System.Collections.Generic.List[byte]
  while ($true) {
    $b = ReadByte $deadline
    if ($b -lt 0) { return $null }
    $header.Add([byte]$b)
    $text = $utf8.GetString($header.ToArray())
    if ($text.EndsWith("`r`n`r`n")) { break }
  }
  if ($text -notmatch "Content-Length:\s*(\d+)") { return $null }
  $len = [int]$Matches[1]; $body = New-Object byte[] $len
  for ($i = 0; $i -lt $len; $i++) { $b = ReadByte $deadline; if ($b -lt 0) { return $null }; $body[$i] = [byte]$b }
  return ($utf8.GetString($body) | ConvertFrom-Json)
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

$deadline = (Get-Date).AddSeconds(40)
Send @{ jsonrpc = "2.0"; id = 1; method = "ping"; params = @{} }
Send @{ jsonrpc = "2.0"; id = 2; method = "account.getQuota"; params = @{} }
while ($true) {
  $msg = Receive $deadline
  if ($null -eq $msg) { Write-Host "Sem resposta em 40 s." -ForegroundColor Yellow; break }
  if ($msg.id -eq 1) { Write-Host "3/4 ping: ok (protocolo $($msg.result.protocolVersion))" -ForegroundColor Green }
  elseif ($msg.id -eq 2) {
    Write-Host "4/4 Resposta de account.getQuota (dados de conta omitidos):" -ForegroundColor Green
    (Hide $msg) | ConvertTo-Json -Depth 10
    break
  }
}
if (-not $p.HasExited) { $p.Kill() }
if ($errTask.Wait(2000) -and $errTask.Result) {
  Write-Host "Mensagens de erro do CLI (primeiras linhas):" -ForegroundColor Yellow
  ($errTask.Result -split "`n" | Select-Object -First 10 | ForEach-Object { if ($_ -match "@") { "<omitido>" } else { $_ } }) -join "`n"
}
