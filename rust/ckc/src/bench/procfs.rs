// The acceptance harness's readings of /proc, /sys + its own cgroup.
use std::{fs::read_to_string, path::Path};

fn field(pid: u32, key: &str) -> String {
    let status = read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
    let line = status.lines().find_map(|l| l.strip_prefix(key));
    line.unwrap_or_default().trim().to_string()
}
// (VmRSS, the larger of VmRSS + VmHWM) in bytes, from one read: the kernel's counters are
// approximate, so a later VmHWM can read lower than an earlier VmRSS.
pub(super) fn memory(pid: u32) -> (u64, u64) {
    let status = read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
    let of = |key: &str| {
        let line = status.lines().find_map(|l| l.strip_prefix(key));
        let kib = line.and_then(|l| l.split_whitespace().next()?.parse::<u64>().ok());
        kib.unwrap_or(0) * 1024
    };
    let rss = of("VmRSS:");
    (rss, rss.max(of("VmHWM:")))
}
pub(super) fn children(pid: u32) -> Vec<u32> {
    let tasks = std::fs::read_dir(format!("/proc/{pid}/task"));
    let of = |t: std::fs::DirEntry| read_to_string(t.path().join("children")).unwrap_or_default();
    let all = tasks.into_iter().flatten().flatten().map(of);
    let pids = all.map(|s| {
        s.split_whitespace()
            .filter_map(|p| p.parse().ok())
            .collect::<Vec<_>>()
    });
    pids.flatten().collect()
}
// Seconds the task waited runnable without a CPU.
pub(crate) fn waited(task: &str) -> f64 {
    let stat = read_to_string(format!("/proc/{task}/schedstat")).unwrap_or_default();
    let ns = stat
        .split_whitespace()
        .nth(1)
        .and_then(|x| x.parse::<u64>().ok());
    ns.unwrap_or(0) as f64 / 1e9
}
fn group(file: &str) -> String {
    let own = read_to_string("/proc/self/cgroup").unwrap_or_default();
    let path = own
        .lines()
        .find_map(|l| l.strip_prefix("0::"))
        .unwrap_or("/");
    let value = read_to_string(format!("/sys/fs/cgroup{path}/{file}"));
    value.unwrap_or_default().trim().to_string()
}
// What the kernel enforces on both processes.
pub(super) fn capsule(prolog: u32) -> String {
    let cpus = |pid| field(pid, "Cpus_allowed_list:");
    let (own, other) = (cpus(std::process::id()), cpus(prolog));
    let (max, swap) = (group("memory.max"), group("memory.swap.max"));
    format!("memory {max} swap {swap} cpus {own} prolog {other}")
}
// The processor package's own sensor, in millidegrees; the machine's other zones measure other parts.
fn package(zones: &Path) -> Option<String> {
    let all = std::fs::read_dir(zones).into_iter().flatten().flatten();
    all.map(|z| z.path()).find_map(|z| {
        let kind = read_to_string(z.join("type")).ok()?;
        (kind.trim() == "x86_pkg_temp").then(|| read_to_string(z.join("temp")).ok())?
    })
}
pub(super) fn host() -> String {
    let load = read_to_string("/proc/loadavg").unwrap_or_default();
    let load = load
        .split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    // The measured clock (APERF/MPERF); scaling_cur_freq reads the floor under some governors.
    let cpus = read_to_string("/proc/cpuinfo").unwrap_or_default();
    let mhz = cpus.lines().filter_map(|l| l.strip_prefix("cpu MHz"));
    let mhz = mhz.map(|l| {
        l.trim_start_matches([' ', '\t', ':'])
            .split('.')
            .next()
            .unwrap_or("")
    });
    let mhz = mhz.collect::<Vec<_>>().join(",");
    let temp = package(Path::new("/sys/class/thermal"));
    let mem = read_to_string("/proc/meminfo").unwrap_or_default();
    let free = mem.lines().find_map(|l| l.strip_prefix("MemAvailable:"));
    format!(
        "load {load}\tmhz {mhz}\tpackage {}\tavailable {}",
        temp.unwrap_or_default().trim(),
        free.unwrap_or_default().trim()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Contract sb2 D5: the log's temperature = the package's, whatever the other zones read.
    #[test]
    fn the_package_sensor_alone_is_read() {
        let dir = std::env::temp_dir().join(format!("ckc-zones-{}", std::process::id()));
        let zone = |name: &str, kind: &str, temp: &str| {
            let at = dir.join(name);
            std::fs::create_dir_all(&at).unwrap();
            std::fs::write(at.join("type"), format!("{kind}\n")).unwrap();
            std::fs::write(at.join("temp"), format!("{temp}\n")).unwrap();
        };
        zone("thermal_zone0", "acpitz", "1000");
        zone("thermal_zone2", "pch_skylake", "2000");
        assert_eq!(package(&dir), None);
        zone("thermal_zone1", "x86_pkg_temp", "3000");
        assert_eq!(package(&dir).as_deref(), Some("3000\n"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
