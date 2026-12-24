// Blocked flock waiters: "<id>: -> FLOCK ADVISORY WRITE <pid> <maj>:<min>:<ino> 0 EOF".
pub fn waits_on(pid: u32, ino: u64) -> bool {
    std::fs::read_to_string("/proc/locks")
        .unwrap()
        .lines()
        .any(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            f.len() > 6
                && f[1] == "->"
                && f[2] == "FLOCK"
                && f[5] == pid.to_string()
                && f[6].rsplit(':').next() == Some(ino.to_string().as_str())
        })
}
