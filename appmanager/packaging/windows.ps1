# Instalator Windows VizRS AppManagera (Inno Setup) z appmanager\target\release\vizrs-appmanager.exe.
#   pwsh appmanager/packaging/windows.ps1 -Version 26.11.3 [-Test]   (z katalogu głównego repo; wynik w dist\)
# -Test: instalacja jak u użytkownika (cicha, dla bieżącego użytkownika), program i skrót w Menu Start, deinstalacja.
# Wspólny dla CI (appmanager.yml, wersja 0.0.0) i wydania (appmanager-release.yml).
param([Parameter(Mandatory)][string]$Version, [switch]$Test)
$ErrorActionPreference = 'Stop'
$exe = 'appmanager/target/release/vizrs-appmanager.exe'
# bez VCRUNTIME140.dll (statyczny CRT, appmanager/.cargo/config.toml)
$t = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe))
if ($t -match '(?i)vcruntime\d+\.dll|msvcp\d+\.dll') { throw "$exe wymaga $($Matches[0]) (Visual C++ Redistributable)" }
# zasoby z build.rs (ikona, manifest, VERSIONINFO) – bez nich plik nie ma ikony ani opisu
$vi = (Get-Item $exe).VersionInfo
if ($vi.FileDescription -ne 'VizRS AppManager') { throw "$exe bez zasobów (VERSIONINFO: '$($vi.FileDescription)') – build.rs" }
"zasoby: $($vi.FileDescription) $($vi.FileVersion)"
# okno startuje przez DirectX 12 (runner bez karty graficznej – programowy WARP, jak maszyna wirtualna)
$p = Start-Process -PassThru $exe -RedirectStandardError am-stderr.txt
Start-Sleep 10
$err = Get-Content -Raw am-stderr.txt -ErrorAction SilentlyContinue
if ($p.HasExited) { throw "okno: program zakończył się (kod $($p.ExitCode)): $err" }
Stop-Process -Id $p.Id -Force
"stderr: $err"
if ($err -notmatch 'okno – wgpu') { throw "okno nie wystartowało przez DirectX 12 (wgpu): $err" }
# zasobnik: ikona, okno chowa się i wraca, „Zakończ” kończy program (polecenia wydaje --tray-test, jak kliknięcia w menu)
$env:VIZRS_CONFIG = Join-Path ([IO.Path]::GetTempPath()) 'vizrs-am-tray'
$p = Start-Process -PassThru $exe -ArgumentList '--tray-test' -RedirectStandardError am-tray.txt
$null = $p.Handle # bez tego ExitCode bywa pusty
$done = $p.WaitForExit(60000)
if (-not $done) { Stop-Process -Id $p.Id -Force }
$env:VIZRS_CONFIG = $null
$err = [IO.File]::ReadAllText((Resolve-Path am-tray.txt))
"zasobnik: $err"
if (-not $done -or $p.ExitCode -ne 0) { throw "zasobnik: program nie zakończył się sam (kod $($p.ExitCode))" }
if ($err -notmatch 'zasobnik – ikona' -or [regex]::Matches($err, 'okno schowane').Count -ne 2 -or [regex]::Matches($err, 'okno pokazane').Count -ne 1) { throw 'zasobnik: okno nie schowało się albo nie wróciło' }
iscc "/DAppVersion=$Version" appmanager/packaging/windows.iss
if ($LASTEXITCODE -ne 0) { throw "iscc: kod $LASTEXITCODE" }
$setup = Get-Item "dist/VizRS-AppManager-$Version-windows-x86_64-setup.exe"
"instalator: $($setup.Name) ($([math]::Round($setup.Length / 1MB, 1)) MB)"
if (-not $Test) { return }
$p = Start-Process -Wait -PassThru $setup.FullName -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', '/LOG=am-install.log'
if ($p.ExitCode -ne 0) { Get-Content am-install.log -Tail 30; throw "instalator: kod $($p.ExitCode)" }
$app = "$env:LOCALAPPDATA\Programs\VizRS AppManager"
if (-not (Test-Path "$app\vizrs-appmanager.exe")) { Get-Content am-install.log -Tail 30; throw "brak $app\vizrs-appmanager.exe" }
$lnk = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\VizRS AppManager.lnk"
if (-not (Test-Path $lnk)) { throw "brak skrótu w Menu Start: $lnk" }
$target = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk).TargetPath
"skrót Menu Start → $target"
if ($target -ne "$app\vizrs-appmanager.exe") { throw "skrót wskazuje $target" }
$reg = Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Get-ItemProperty | Where-Object { $_.DisplayName -like 'VizRS AppManager*' }
if (-not $reg) { throw 'brak wpisu w Programach i funkcjach' }
"Programy i funkcje: $($reg.DisplayName) $($reg.DisplayVersion)"
$p = Start-Process -Wait -PassThru "$app\unins000.exe" -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'
Start-Sleep 3
if ($p.ExitCode -ne 0 -or (Test-Path "$app\vizrs-appmanager.exe") -or (Test-Path $lnk)) { throw 'deinstalacja nie usunęła programu albo skrótu' }
'instalator: zainstalowany, skrót w Menu Start, odinstalowany'
