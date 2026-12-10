# Test the installed product, not Tauri's staging directory.
$ErrorActionPreference = 'Stop'
$installer = @(Get-ChildItem src-tauri/target/release/bundle/nsis/*setup.exe)
if ($installer.Count -ne 1) { throw 'Expected exactly one NSIS installer' }
& 7z l $installer[0].FullName
if ($LASTEXITCODE -ne 0) { throw 'Cannot list NSIS archive' }

# Use native separators: NSIS stripped the slash in RUNNER_TEMP/ig-installed.
$requested = Join-Path $env:RUNNER_TEMP 'ig-installed'
Write-Host "Requested /D=$requested"
$p = Start-Process $installer[0].FullName -ArgumentList "/S", "/D=$requested" -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "Installer exit $($p.ExitCode)" }
$keys = foreach ($hive in 'HKCU:', 'HKLM:') {
    foreach ($prefix in 'Software', 'Software\WOW6432Node') {
        $key = "$hive\$prefix\Microsoft\Windows\CurrentVersion\Uninstall\Immergreen PDF"
        if (Test-Path -LiteralPath $key) { Get-ItemProperty -LiteralPath $key }
    }
}
$roots = @($keys | Where-Object DisplayName -eq 'Immergreen PDF' |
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
foreach ($name in 'immergreen-pdf.exe', 'runtime\ig-worker.exe', 'runtime\ig-write.exe', 'runtime\ig-pages.exe', 'runtime\ig-pixels.exe', 'runtime\ig-media.exe', 'runtime\pdfium.dll') {
    $file = Join-Path $root $name
    if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing required installed file: $file" }
    Write-Host "$name SHA256=$((Get-FileHash -LiteralPath $file).Hash)"
}
python scripts/package-audit.py src-tauri/runtime $env:IG_RUNTIME $root
if ($LASTEXITCODE -ne 0) { throw 'Installed package inventory failed' }
python scripts/ocr_audit.py --windows-no-ocr $env:IG_RUNTIME
if ($LASTEXITCODE -ne 0) { throw 'Unexpected files in installed Windows runtime (OCR deferred)' }
Write-Host "Testing installed worker: $env:IG_RUNTIME\ig-worker.exe"
python -m unittest discover -s tests -v
if ($LASTEXITCODE -ne 0) { throw 'Installed worker tests failed' }
$env:IG_DESKTOP_BINARY = Join-Path $root 'immergreen-pdf.exe'
python -m unittest discover -s tests/m8 -v
if ($LASTEXITCODE -ne 0) { throw 'Installed CLI/package checks failed' }
Remove-Item Env:IG_DESKTOP_BINARY
