# Installe Lisiere pour la personne qui le lance. Usage, depuis PowerShell :
#   powershell -ExecutionPolicy Bypass -File scripts\installer.ps1
# Le jeu va dans %LOCALAPPDATA%\Programs\Lisiere, avec une entree dans le menu Demarrer.
# DESTINATION choisit un autre dossier. Texte sans accents : PowerShell 5 lirait mal les autres.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
if (-not $env:CARGO_BUILD_JOBS) { $env:CARGO_BUILD_JOBS = "4" }
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  Write-Error "Il manque Rust : l'installer depuis https://rustup.rs, avec les outils C++ de Visual Studio."
}

cargo build --release --locked -p lisiere -p lisiere-tool
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& target\release\lisiere-tool.exe verifier data
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$app = $env:DESTINATION
if (-not $app) { $app = Join-Path $env:LOCALAPPDATA "Programs\Lisiere" }
$program = Join-Path $app "bin\lisiere.exe"
# Ne jamais remplir un dossier qui sert a autre chose.
if ((Test-Path $app) -and -not (Test-Path $program) -and (Get-ChildItem $app -Force | Select-Object -First 1)) {
  Write-Error "$app existe deja et n'est pas ce jeu : rien n'a ete installe."
}
$share = Join-Path $app "share\lisiere-data"
New-Item -ItemType Directory -Force (Join-Path $app "bin"), $share | Out-Null
Copy-Item target\release\lisiere.exe $program -Force
Copy-Item packaging\icon.ico (Join-Path $app "lisiere.ico") -Force
Copy-Item LICENSE (Join-Path $app "LICENSE.txt") -Force
# Seulement les donnees du jeu : les parties sont dans %APPDATA%\lisiere.
$data = Join-Path $share "data"
if (Test-Path $data) { Remove-Item $data -Recurse -Force }
Copy-Item data $data -Recurse

$name = "Lisi$([char]0xE8)re"
$menu = Join-Path ([Environment]::GetFolderPath("Programs")) "$name.lnk"
$link = (New-Object -ComObject WScript.Shell).CreateShortcut($menu)
$link.TargetPath = $program
$link.WorkingDirectory = $app
$link.IconLocation = Join-Path $app "lisiere.ico"
$link.Save()
Write-Host "Jeu installe : $program"
