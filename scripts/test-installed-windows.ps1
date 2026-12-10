# Test the installed product, not Tauri's staging directory.
$ErrorActionPreference = 'Stop'
$evergreen = @(Get-ChildItem "${env:ProgramFiles(x86)}\Microsoft\EdgeWebView\Application\*\msedgewebview2.exe" -ErrorAction SilentlyContinue | ForEach-Object { $_.VersionInfo.ProductVersion } | Sort-Object -Unique)
if (!$evergreen.Count) { throw 'System Evergreen pre-installation not established; installer does not fetch it' }
Write-Host "System WebView2 version(s) before install: $($evergreen -join ', ')"
$installer = @(Get-ChildItem src-tauri/target/release/bundle/nsis/*setup.exe)
if ($installer.Count -ne 1) { throw 'Expected exactly one NSIS installer' }
$listing = & 7z l -slt $installer[0].FullName
if ($LASTEXITCODE -ne 0) { throw 'Cannot list NSIS archive' }
$names = @($listing | Where-Object { $_ -like 'Path = *' } | ForEach-Object { $_.Substring(7) })
if ($names.Count -lt 4) { throw 'Incomplete NSIS inventory' }
if ($names | Where-Object { $_ -match '(?i)(^|[\\/])(MicrosoftEdgeWebView2.*\.exe|msedgewebview2\.exe|WebView2Loader\.dll)$' }) { throw 'Unexpected Microsoft runtime/loader payload' }
Write-Host "NSIS_STATIC entries=$($names.Count) installer_sha256=$((Get-FileHash $installer[0].FullName).Hash)"
$names | Where-Object { $_ -match '\.(dll|exe)$' -and ![IO.Path]::IsPathRooted($_) } | ForEach-Object { Write-Host "NSIS_BINARY $_" }

# Use native separators: NSIS stripped the slash in RUNNER_TEMP/ig-installed.
$requested = Join-Path $env:RUNNER_TEMP 'ig-installed'
Write-Host "Requested /D=$requested"
$p = Start-Process $installer[0].FullName -ArgumentList "/S", "/D=$requested" -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "Installer exit $($p.ExitCode)" }
$keys = foreach ($hive in 'HKCU:', 'HKLM:') {
    foreach ($prefix in 'Software', 'Software\WOW6432Node') {
        $key = "$hive\$prefix\Microsoft\Windows\CurrentVersion\Uninstall\pdf-Geass"
        if (Test-Path -LiteralPath $key) { Get-ItemProperty -LiteralPath $key }
    }
}
$roots = @($keys | Where-Object DisplayName -eq 'pdf-Geass' |
    ForEach-Object { Write-Host "Registry: $($_.PSPath) InstallLocation=$($_.InstallLocation)"; $_.InstallLocation.Trim('"') } |
    Sort-Object -Unique)
if ($roots.Count -ne 1) { throw "Expected one registered install root; got $($roots.Count)" }
$root = (Resolve-Path -LiteralPath $roots[0]).Path
if ($root.StartsWith("$env:GITHUB_WORKSPACE\", [StringComparison]::OrdinalIgnoreCase) -or
    !(Test-Path -LiteralPath (Join-Path $root 'uninstall.exe') -PathType Leaf)) {
    throw "Not a separate NSIS installation: $root"
}
Write-Host "Originally searched: $requested ; actual: $root"
cmd /c "dir /s /a `"$root`""
if ($LASTEXITCODE -ne 0) { throw 'Cannot list installation' }

if (![string]::Equals($root, $requested, [StringComparison]::OrdinalIgnoreCase)) {
    throw "NSIS did not honor /D=$requested (registered: $root)"
}
$env:IG_RUNTIME = Join-Path $root 'runtime'
foreach ($name in 'pdf-geass.exe', 'runtime\ig-worker.exe', 'runtime\ig-write.exe', 'runtime\ig-pages.exe', 'runtime\ig-pixels.exe', 'runtime\ig-media.exe', 'runtime\ig-layer.exe', 'runtime\ocr\ig-ocr.exe', 'runtime\pdfium.dll') {
    $file = Join-Path $root $name
    if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing required installed file: $file" }
    Write-Host "$name SHA256=$((Get-FileHash -LiteralPath $file).Hash)"
}
$vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -property installationPath
$dumpbin = (Get-ChildItem "$vs\VC\Tools\MSVC\*\bin\Hostx64\x64\dumpbin.exe" | Sort-Object FullName -Descending | Select-Object -First 1).FullName
foreach ($bin in Get-ChildItem -LiteralPath $root -Recurse -File | Where-Object Extension -in '.dll','.exe') {
    $raw = & $dumpbin /nologo /dependents $bin.FullName
    if ($LASTEXITCODE) { throw 'Could not inventory installed PE imports' }
    $imports = @($raw | Where-Object { $_ -match '^\s*[\w.-]+\.dll\s*$' } | ForEach-Object { $_.Trim() } | Sort-Object -Unique)
    Write-Host "INSTALLED_PE $($bin.Name): $($imports -join ', ')"
}
python scripts/package-audit.py src-tauri/runtime $env:IG_RUNTIME $root
if ($LASTEXITCODE -ne 0) { throw 'Installed package inventory failed' }
python scripts/ocr_audit.py --windows-runtime $env:IG_RUNTIME
if ($LASTEXITCODE -ne 0) { throw 'Unexpected files in installed Windows runtime' }
Write-Host "Testing installed worker: $env:IG_RUNTIME\ig-worker.exe"
python -m unittest discover -s tests -v
if ($LASTEXITCODE -ne 0) { throw 'Installed worker tests failed' }
# OCR through the installed wrapper and layer writer: English must pass; Indonesian skips only when the OS pack is absent.
python -m unittest discover -s tests/m4 -p test_ocr.py -v
if ($LASTEXITCODE -ne 0) { throw 'Installed OCR tests failed' }
$env:IG_DESKTOP_BINARY = Join-Path $root 'pdf-geass.exe'
python -m unittest discover -s tests/m8 -v
if ($LASTEXITCODE -ne 0) { throw 'Installed CLI/package checks failed' }
Remove-Item Env:IG_DESKTOP_BINARY
