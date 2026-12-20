#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Network { pub ssid: String, pub signal: u8, pub secured: bool, pub active: bool }

/// Sortie de `nmcli -t -f ACTIVE,SSID,SIGNAL,SECURITY dev wifi`.
pub fn parse_nmcli(out: &str) -> Vec<Network> {
    let mut nets: Vec<Network> = Vec::new();
    for line in out.lines() {
        // découpe sur ':' non échappés
        let mut fields = Vec::new();
        let mut cur = String::new();
        let mut it = line.chars();
        while let Some(c) = it.next() {
            match c {
                '\\' => { if let Some(n) = it.next() { cur.push(n); } }
                ':' => fields.push(std::mem::take(&mut cur)),
                _ => cur.push(c),
            }
        }
        fields.push(cur);
        if fields.len() != 4 { continue; }
        let Ok(signal) = fields[2].trim().parse::<u8>() else { continue };
        let ssid = fields[1].clone();
        if ssid.is_empty() { continue; }
        let net = Network {
            ssid,
            signal: signal.min(100),
            secured: !fields[3].trim().is_empty() && fields[3].trim() != "--",
            active: fields[0] == "yes" || fields[0] == "oui",
        };
        if let Some(old) = nets.iter_mut().find(|n| n.ssid == net.ssid) {
            let active = old.active || net.active;
            if net.signal > old.signal { *old = net; }
            old.active = active;
        } else {
            nets.push(net);
        }
    }
    nets.sort_by(|a, b| b.active.cmp(&a.active).then(b.signal.cmp(&a.signal)));
    nets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_escapes_dedups_and_sorts() {
        let out = "non:Livebox-1234:52:WPA2\nyes:Box\\:5G:80:WPA2 WPA3\nnon::40:WPA2\nnon:Livebox-1234:70:WPA2\nnon:Café gratuit:30:\n";
        let n = parse_nmcli(out);
        assert_eq!(n, vec![
            Network { ssid: "Box:5G".into(), signal: 80, secured: true, active: true },
            Network { ssid: "Livebox-1234".into(), signal: 70, secured: true, active: false },
            Network { ssid: "Café gratuit".into(), signal: 30, secured: false, active: false },
        ]);
    }

    #[test]
    fn garbage_gives_empty() {
        assert!(parse_nmcli("").is_empty());
        assert!(parse_nmcli("Error: NetworkManager is not running.\n").is_empty());
    }
}
