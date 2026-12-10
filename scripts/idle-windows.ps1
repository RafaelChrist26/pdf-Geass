# Read-only socket-table samples, no elevated audit policy and no packet payload.
param([Parameter(Mandatory=$true)][int]$RootProcess)
$ErrorActionPreference = 'Stop'
$rows = @()
$clock = [Diagnostics.Stopwatch]::StartNew()
while ($clock.Elapsed.TotalSeconds -lt 12) {
    $all = @(Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,CreationDate,Name,CommandLine)
    $birth = @{}; foreach ($p in $all) { $birth[[int]$p.ProcessId] = $p.CreationDate }
    $tree = [Collections.Generic.HashSet[int]]::new()
    [void]$tree.Add($RootProcess)
    do {
        $old = $tree.Count
        foreach ($p in $all) { if ($tree.Contains([int]$p.ParentProcessId) -and $birth.ContainsKey([int]$p.ParentProcessId) -and $p.CreationDate -ge $birth[[int]$p.ParentProcessId]) { [void]$tree.Add([int]$p.ProcessId) } }
    } while ($tree.Count -ne $old)
    $nonlocal = 0; $kinds = @{}
    $time = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
    foreach ($c in Get-NetTCPConnection) {
        if (!$tree.Contains([int]$c.OwningProcess) -or $c.State -in 'Listen','Bound','Closed' -or $c.RemotePort -eq 0) { continue }
        $addr = [Net.IPAddress]::Parse($c.RemoteAddress)
        if ($addr.IsIPv4MappedToIPv6) { $addr = $addr.MapToIPv4() }
        if (![Net.IPAddress]::IsLoopback($addr)) {
            $nonlocal++
            $owner = $all | Where-Object ProcessId -eq $c.OwningProcess | Select-Object -First 1
            $role = if ($c.OwningProcess -eq $RootProcess) { 'app' } elseif ($owner.Name -eq 'msedgewebview2.exe') {
                if ($owner.CommandLine -like '*network.mojom.NetworkService*') { 'webview-network-service' } else { 'webview' }
            } else { 'other-descendant' }
            $port = if ($c.RemotePort -in 80,443) { [string]$c.RemotePort } else { 'other-port' }
            $bytes = $addr.GetAddressBytes()
            $scope = if ($addr.Equals([Net.IPAddress]::Any) -or $addr.Equals([Net.IPAddress]::IPv6Any)) { 'unspecified' } elseif ($addr.IsIPv6LinkLocal -or ($bytes.Length -eq 4 -and $bytes[0] -eq 169 -and $bytes[1] -eq 254)) { 'link-local' } elseif ($bytes.Length -eq 4 -and ($bytes[0] -eq 10 -or ($bytes[0] -eq 192 -and $bytes[1] -eq 168) -or ($bytes[0] -eq 172 -and $bytes[1] -ge 16 -and $bytes[1] -le 31))) { 'private' } else { 'other' }
            $kinds["$role/${port}/${scope}/$($c.State)"] = 1
        }
    }
    $rows += @{time=$time; end=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(); processes=$tree.Count; nonlocal=$nonlocal; kinds=@($kinds.Keys)}
    Start-Sleep -Milliseconds 150
}
ConvertTo-Json -Depth 4 -Compress -InputObject @($rows)
