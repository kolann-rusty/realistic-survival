# Prépare l'instance d'essai « Essai Realistic Survival » : le mod seul, sans aucun autre mod.
# Règle de Kolann (13/12/2026) : le mod se teste sans autre mod.
#
# Usage, depuis n'importe quel dossier :  & "<dossier du mod>\outils\essai-seul.ps1"
# Puis, par le MCP du lanceur : play { instance: "essai-realistic-survival", offscreen: true },
# game_open { world: "essai-seul" }. Le journal du jeu est dans <instance>\logs\latest.log
# (l'outil game_logs peut rendre celui de l'instance principale).

$lanceur  = "$env:LOCALAPPDATA\Programs\Horizon Launcher\horizon-launcher.exe"
$id       = "essai-realistic-survival"
$instance = Join-Path $env:APPDATA "horizon\instances\$id"
$version  = "nightly-2026-12-13-7ec3f5b"   # la build épinglée dans horizon-mod.toml
$mod      = Split-Path -Parent $PSScriptRoot

function Test-Etape($nom) {
    if ($LASTEXITCODE -ne 0) { Write-Host "Échec : $nom (code $LASTEXITCODE)"; exit 1 }
}

if (-not (Test-Path $instance)) {
    & $lanceur instance create "Essai Realistic Survival"; Test-Etape "création de l'instance"
}
# À chaque passage : une instance déjà créée suit aussi la version épinglée par le mod.
& $lanceur instance version $id $version; Test-Etape "choix de la version"

Push-Location $mod
cargo horizon-mod build 2>&1 | ForEach-Object { "$_" }
$code = $LASTEXITCODE
Pop-Location
if ($code -ne 0) { Write-Host "Échec : empaquetage du mod (code $code)"; exit 1 }

# Un seul mod natif, un seul mod activé : tout autre mod est retiré de l'instance d'essai.
$natifs = Join-Path $instance "horizon-native-mods"
New-Item -ItemType Directory -Force $natifs | Out-Null
Get-ChildItem $natifs -File | Where-Object { $_.Name -ne "realistic_survival.hmod" } | Remove-Item
Copy-Item (Join-Path $mod "target\horizon-mod\realistic_survival.hmod") $natifs -Force
Set-Content (Join-Path $instance "horizon-mods.txt") "mod.realistic_survival:true" -Encoding utf8NoBOM
$wasm = Join-Path $instance "horizon-mods"
if (Test-Path $wasm) { Get-ChildItem $wasm | Remove-Item -Recurse }

& $lanceur native-build --instance $id --trust-native-code 2>&1 | ForEach-Object { "$_" }
Test-Etape "construction"
Write-Host "Instance d'essai prête : realistic_survival seul."
