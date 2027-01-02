# Sonda da cota do Gemini (Antigravity CLI ou Gemini CLI) e do Muse Code
# (pesquisa dos provedores, 01/01/2027). Pergunta ao próprio CLI instalado, pelo
# comando de leitura oficial (`agy usage --json` e `muse usage --json`), sem
# rodar o modelo, e mostra a resposta para virar fixture sintética. Não lê o
# login de nenhum deles: quem fala com o Google e a Meta é o CLI.
# Textos com "@" (e-mail) e campos de conta ou de token viram "<omitido>".
# Uso, no PowerShell: powershell -ExecutionPolicy Bypass -File .\gemini-muse-usage-probe.ps1

$ErrorActionPreference = "Continue"
$sensitive = '(?i)email|account|user|login|token|secret|apikey|api_key|^id$|uid|org'

function Mask($value, $key) {
  if ($null -eq $value) { return $null }
  if ($key -and $key -match $sensitive -and -not ($value -is [System.Management.Automation.PSCustomObject]) -and -not ($value -is [array])) { return "<omitido>" }
  if ($value -is [string]) { if ($value -match '@') { return "<omitido>" } else { return $value } }
  if ($value -is [array]) { return @($value | ForEach-Object { Mask $_ $null }) }
  if ($value -is [System.Management.Automation.PSCustomObject]) {
    $o = [ordered]@{}
    foreach ($p in $value.PSObject.Properties) { $o[$p.Name] = Mask $p.Value $p.Name }
    return [PSCustomObject]$o
  }
  return $value
}

function Run($exe, $arguments, $seconds) {
  $psi = New-Object System.Diagnostics.ProcessStartInfo
  $psi.FileName = $exe; $psi.Arguments = $arguments
  $psi.UseShellExecute = $false; $psi.CreateNoWindow = $true
  $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.RedirectStandardInput = $true
  $p = [System.Diagnostics.Process]::Start($psi)
  $p.StandardInput.Close()
  $o = $p.StandardOutput.ReadToEndAsync(); $e = $p.StandardError.ReadToEndAsync()
  if (-not $p.WaitForExit($seconds * 1000)) { try { $p.Kill() } catch {} ; return @{ code = "tempo esgotado ($seconds s)"; out = ""; err = "" } }
  return @{ code = $p.ExitCode; out = $o.Result; err = $e.Result }
}

function Show($text) {
  $t = "$text".Trim()
  if ($t -eq "") { Write-Host "    (vazio)"; return }
  try {
    $json = $t | ConvertFrom-Json -ErrorAction Stop
    Write-Host ((Mask $json $null) | ConvertTo-Json -Depth 20)
  } catch {
    $t -split "`n" | Select-Object -First 40 | ForEach-Object { Write-Host ("    " + ($_ -replace '\S+@\S+', '<omitido>')) }
  }
}

function Probe($label, $names, $usageArgs, $folders) {
  Write-Host ""
  Write-Host "=== $label ===" -ForegroundColor Cyan
  $cmd = $null
  foreach ($n in $names) {
    $cmd = Get-Command $n -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($cmd) { break }
  }
  # Fora do PATH: as pastas em que o instalador oficial costuma pôr o CLI.
  if ($null -eq $cmd) {
    foreach ($f in $folders) {
      foreach ($n in $names) {
        foreach ($ext in @("exe", "cmd")) {
          $path = Join-Path ([Environment]::ExpandEnvironmentVariables($f)) "$n.$ext"
          if (Test-Path $path) { $cmd = Get-Item $path; Write-Host "Achado fora do PATH." -ForegroundColor Yellow; break }
        }
        if ($cmd) { break }
      }
      if ($cmd) { break }
    }
  }
  if ($null -eq $cmd) {
    Write-Host "Não encontrado no PATH nem em: $($folders -join '; ')" -ForegroundColor Yellow
    return
  }
  if ($cmd.Source) { $exe = $cmd.Source } else { $exe = $cmd.FullName }
  $cmd = [PSCustomObject]@{ Source = $exe; Name = [IO.Path]::GetFileName($exe) }
  Write-Host "Caminho: $($cmd.Source)"
  $v = Run $cmd.Source "--version" 20
  Write-Host "Versão: $("$($v.out)$($v.err)".Trim())"
  if (-not $usageArgs) { Write-Host "(este CLI não tem comando de cota fora da tela interativa; só a versão)"; return }
  Write-Host "Rodando: $($cmd.Name) $usageArgs"
  $r = Run $cmd.Source $usageArgs 30
  Write-Host "Código de saída: $($r.code)"
  Write-Host "Saída:"; Show $r.out
  if ("$($r.err)".Trim() -ne "") { Write-Host "Erros:"; Show $r.err }
}

Probe "Antigravity CLI (Gemini)" @("agy") "usage --json" @("%LOCALAPPDATA%\agy\bin", "%USERPROFILE%\.local\bin")
Probe "Gemini CLI" @("gemini") $null @("%APPDATA%\npm")
Probe "Muse Code (Meta)" @("muse") "usage --json" @("%USERPROFILE%\.local\bin", "%LOCALAPPDATA%\muse\bin", "%LOCALAPPDATA%\Programs\muse")

# O app Antigravity (editor) é separado do CLI: só informa se está instalado.
Write-Host ""
Write-Host "=== App Antigravity (editor) ===" -ForegroundColor Cyan
$app = @("%LOCALAPPDATA%\Programs\Antigravity", "%ProgramFiles%\Antigravity") |
  ForEach-Object { [Environment]::ExpandEnvironmentVariables($_) } | Where-Object { Test-Path $_ }
if ($app) { Write-Host "Instalado em: $($app -join '; ')" } else { Write-Host "Não encontrado." }
Write-Host ""
Write-Host "Pronto. Tire um print desta janela (ou copie o texto) e mande no chat." -ForegroundColor Green
