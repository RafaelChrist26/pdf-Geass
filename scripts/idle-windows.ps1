# Read-only socket-table samples, no elevated audit policy and no packet payload.
param([Parameter(Mandatory=$true)][int]$RootProcess)
$ErrorActionPreference = 'Stop'
$rows = @()
$clock = [Diagnostics.Stopwatch]::StartNew()
while ($clock.Elapsed.TotalSeconds -lt 12) {
    $all = @(Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId)
    $tree = [Collections.Generic.HashSet[int]]::new()
    [void]$tree.Add($RootProcess)
    do {
        $old = $tree.Count
        foreach ($p in $all) { if ($tree.Contains([int]$p.ParentProcessId)) { [void]$tree.Add([int]$p.ProcessId) } }
    } while ($tree.Count -ne $old)
    $nonlocal = 0
    $time = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
    foreach ($c in Get-NetTCPConnection) {
        if (!$tree.Contains([int]$c.OwningProcess) -or $c.State -in 'Listen','Bound','Closed' -or $c.RemotePort -eq 0) { continue }
        $addr = [Net.IPAddress]::Parse($c.RemoteAddress)
        if ($addr.IsIPv4MappedToIPv6) { $addr = $addr.MapToIPv4() }
        if (![Net.IPAddress]::IsLoopback($addr)) { $nonlocal++ }
    }
    $rows += @{time=$time; end=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(); processes=$tree.Count; nonlocal=$nonlocal}
    Start-Sleep -Milliseconds 150
}
ConvertTo-Json -Compress -InputObject @($rows)
