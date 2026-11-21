# AI Agent Island installer for Windows 11.
#   irm https://raw.githubusercontent.com/Juanmeve837/ai-agent-island/main/install.ps1 | iex
# Options (run the script block with arguments):
#   & ([scriptblock]::Create((irm https://raw.githubusercontent.com/Juanmeve837/ai-agent-island/main/install.ps1))) -Autostart
#   & ([scriptblock]::Create((irm https://raw.githubusercontent.com/Juanmeve837/ai-agent-island/main/install.ps1))) -Uninstall
param([switch]$Autostart, [switch]$Uninstall)

$ErrorActionPreference = 'Stop'
$repo     = 'Juanmeve837/ai-agent-island'
$asset    = 'ai-agent-island-x64.exe'
$dir      = Join-Path $env:LOCALAPPDATA 'Programs\AI Agent Island'
$exe      = Join-Path $dir 'ai-agent-island.exe'
$menu     = Join-Path ([Environment]::GetFolderPath('Programs')) 'AI Agent Island.lnk'
$startup  = Join-Path ([Environment]::GetFolderPath('Startup')) 'AI Agent Island.lnk'

Get-Process ai-agent-island -ErrorAction SilentlyContinue | Stop-Process -Force

if ($Uninstall) {
    Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item $menu, $startup -Force -ErrorAction SilentlyContinue
    Write-Host 'AI Agent Island uninstalled.'
    return
}

if (-not (Get-Command herdr -ErrorAction SilentlyContinue)) {
    Write-Warning 'Herdr (https://herdr.dev) was not found in PATH. The island needs it to show your agents.'
}

$release = Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest" -Headers @{ 'User-Agent' = 'ai-agent-island-installer' }
$bin = $release.assets | Where-Object name -eq $asset
$sum = $release.assets | Where-Object name -eq "$asset.sha256"
if (-not $bin -or -not $sum) { throw "Release $($release.tag_name) has no $asset" }

New-Item -ItemType Directory -Force $dir | Out-Null
$tmp = Join-Path $dir 'download.tmp'
Write-Host "Downloading AI Agent Island $($release.tag_name)..."
Invoke-WebRequest $bin.browser_download_url -OutFile $tmp -UseBasicParsing
$expected = ((Invoke-RestMethod $sum.browser_download_url -Headers @{ 'User-Agent' = 'ai-agent-island-installer' }) -split '\s+')[0]
$actual = (Get-FileHash $tmp -Algorithm SHA256).Hash
if ($actual -ne $expected.ToUpper()) { Remove-Item $tmp; throw 'Checksum mismatch: download aborted.' }
Move-Item $tmp $exe -Force

$shell = New-Object -ComObject WScript.Shell
foreach ($lnk in @($menu) + $(if ($Autostart) { @($startup) } else { @() })) {
    $s = $shell.CreateShortcut($lnk); $s.TargetPath = $exe; $s.WorkingDirectory = $dir; $s.Save()
}

Start-Process $exe
Write-Host "Installed to $dir and started. Find it as 'AI Agent Island' in the Start menu."
