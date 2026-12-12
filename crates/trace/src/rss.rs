//! Resident memory of a process and everything it started.

pub(crate) struct Tree {
    /// The whole tree, in KiB.
    pub rss_kb: u64,
    /// The root process alone.
    pub self_kb: u64,
    pub procs: u32,
}

/// (pid, parent pid, resident KiB) of every process.
#[cfg(target_os = "linux")]
fn processes() -> Option<Vec<(u32, u32, u64)>> {
    let page_kb = 4; // 4 KiB pages on the targets we run on.
    let mut out = Vec::new();
    for entry in std::fs::read_dir("/proc").ok()?.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };
        // The command may hold spaces and parentheses: fields follow the last ')'.
        let Some(rest) = stat.rfind(')').map(|i| &stat[i + 1..]) else {
            continue;
        };
        let fields: Vec<&str> = rest.split_whitespace().collect();
        // rest[0] is the state (field 3); ppid is field 4, rss (pages) field 24.
        let (Some(ppid), Some(rss)) = (
            fields.get(1).and_then(|s| s.parse().ok()),
            fields.get(21).and_then(|s| s.parse::<u64>().ok()),
        ) else {
            continue;
        };
        out.push((pid, ppid, rss * page_kb));
    }
    Some(out)
}

#[cfg(all(unix, not(target_os = "linux")))]
fn processes() -> Option<Vec<(u32, u32, u64)>> {
    let output = std::process::Command::new("ps")
        .args(["-A", "-o", "pid=,ppid=,rss="])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    Some(
        text.lines()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                Some((
                    parts.next()?.parse().ok()?,
                    parts.next()?.parse().ok()?,
                    parts.next()?.parse().ok()?,
                ))
            })
            .collect(),
    )
}

#[cfg(not(unix))]
fn processes() -> Option<Vec<(u32, u32, u64)>> {
    None
}

pub(crate) fn process_tree(root: u32) -> Option<Tree> {
    let all = processes()?;
    let mut tree = Tree {
        rss_kb: 0,
        self_kb: 0,
        procs: 0,
    };
    let mut frontier = vec![root];
    let mut seen = std::collections::HashSet::new();
    while let Some(pid) = frontier.pop() {
        if !seen.insert(pid) {
            continue;
        }
        for &(child, parent, rss) in &all {
            if child == pid {
                tree.rss_kb += rss;
                tree.procs += 1;
                if pid == root {
                    tree.self_kb = rss;
                }
            }
            if parent == pid && child != pid {
                frontier.push(child);
            }
        }
    }
    (tree.procs > 0).then_some(tree)
}

#[cfg(all(test, unix))]
mod tests {
    #[test]
    fn this_process_has_memory() {
        let tree = super::process_tree(std::process::id()).unwrap();
        assert!(tree.self_kb > 0);
        assert!(tree.rss_kb >= tree.self_kb);
    }
}
