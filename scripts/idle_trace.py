"""Trace destinations, not content. Report counts only; never persist raw traces."""
import ipaddress,re
def audit(paths,start_ms,stop_ms):
    if not paths or stop_ms-start_ms<9500:raise ValueError('No substantive idle window')
    loopback=remote=0
    for p in paths:
        with p.open(errors='replace') as f:
            for line in f:
                stamp=re.match(r'^(\d+\.\d+) ',line)
                if not stamp or not start_ms<=float(stamp[1])*1000<=stop_ms:continue
                if not re.search(r'sa_family=AF_INET6?\b',line):continue
                ips=re.findall(r'inet_addr\("([^"]+)"\)|inet_pton\(AF_INET6, "([^"]+)"',line)
                if not ips:raise ValueError('Unrecognized network destination')
                for a,b in ips:
                    addr=ipaddress.ip_address(a or b)
                    if addr.is_loopback:loopback+=1
                    else:remote+=1
    return dict(window_ms=stop_ms-start_ms,traced_tasks=len(paths),loopback=loopback,non_loopback=remote)
