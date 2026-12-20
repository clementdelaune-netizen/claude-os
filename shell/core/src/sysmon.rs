//! Moniteur du PC : mémoire et processeur (widget du bureau).

/// /proc/meminfo → (utilisé, total) en kio.
pub fn mem(meminfo: &str) -> Option<(u64, u64)> {
    let get = |k: &str| {
        meminfo.lines().find(|l| l.starts_with(k))?.split_whitespace().nth(1)?.parse::<u64>().ok()
    };
    let (total, avail) = (get("MemTotal:")?, get("MemAvailable:")?);
    Some((total.saturating_sub(avail), total))
}
/// Première ligne « cpu » de /proc/stat → (occupé, total) en jiffies.
pub fn cpu_times(stat: &str) -> Option<(u64, u64)> {
    let line = stat.lines().find(|l| l.starts_with("cpu "))?;
    let v: Vec<u64> = line.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
    if v.len() < 4 {
        return None;
    }
    let total: u64 = v.iter().take(8).sum();
    let idle = v[3] + v.get(4).copied().unwrap_or(0);
    Some((total - idle, total))
}
/// Pourcentage d'occupation entre deux relevés.
pub fn cpu_percent(prev: (u64, u64), now: (u64, u64)) -> u8 {
    let dt = now.1.saturating_sub(prev.1);
    if dt == 0 {
        return 0;
    }
    ((now.0.saturating_sub(prev.0) * 100) / dt).min(100) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory() {
        let m = "MemTotal:        3906228 kB\nMemFree:          200000 kB\nMemAvailable:    2906228 kB\n";
        assert_eq!(mem(m), Some((1000000, 3906228)));
        assert_eq!(mem("rien"), None);
    }
    #[test]
    fn cpu() {
        let a = cpu_times("cpu  100 0 100 700 100 0 0 0 0 0\ncpu0 1 2 3\n").unwrap();
        assert_eq!(a, (200, 1000));
        let b = cpu_times("cpu  150 0 150 750 150 0 0 0 0 0\n").unwrap();
        assert_eq!(cpu_percent(a, b), 50);
        assert_eq!(cpu_percent(a, a), 0);
        assert_eq!(cpu_times(""), None);
    }
}
