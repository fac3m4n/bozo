//! What each machine on this server has written since its memory was last kept, as Virtax's kernel module counts it.
//!
//! A machine's memory is a chain of layers. Every write goes to the top one, and a point or a hibernation freezes that
//! one and starts another. So the size of the top layer is what a hibernation would still have to save, to the page.
//! Virtax does not tell it anywhere else.
//!
//! The layout is that of `worker/kernel/c/abi.h` in Virtax, "GPL-2.0-only OR MIT", used here under MIT. Copyright (c)
//! 2026 Azin Tech Operating Company B.V. See LICENSE-virtax-abi.

use std::collections::BTreeMap;

/// The number of the module's interface that this was written for.
#[cfg(target_os = "linux")]
const ABI: &str = "2";

/// MiB for each machine by its id. An error when the module is not there, is not ours to ask, or speaks another ABI.
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
pub fn unsaved() -> anyhow::Result<BTreeMap<String, u64>> {
    use std::os::fd::AsRawFd;

    use anyhow::Context;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Listed {
        region: [u8; 64],
        own: [u8; 64],
        memory: [u8; 64],
        size: u64,
        held: u64,
        away: u64,
        taken: u32,
        mapped: u32,
    }
    #[repr(C)]
    struct Regions {
        entries: u64,
        capacity: u64,
        from: u64,
        count: u64,
        total: u64,
    }
    const NOTHING: Listed = Listed {
        region: [0; 64],
        own: [0; 64],
        memory: [0; 64],
        size: 0,
        held: 0,
        away: 0,
        taken: 0,
        mapped: 0,
    };
    // _IOWR('x', 16, struct regions)
    const LIST: u64 = (3 << 30) | ((size_of::<Regions>() as u64) << 16) | ((b'x' as u64) << 8) | 16;

    let abi = std::fs::read_to_string("/sys/module/virtax_host/parameters/abi")
        .context("Virtax's kernel module is not on this host")?;
    anyhow::ensure!(
        abi.trim() == ABI,
        "Virtax's kernel module speaks ABI {}, not {ABI}",
        abi.trim()
    );
    let control = std::fs::File::options()
        .read(true)
        .write(true)
        .open("/dev/virtax-control")
        .context("opening /dev/virtax-control")?;
    let mut entries = vec![NOTHING; 1024];
    let mut pages: BTreeMap<String, u64> = BTreeMap::new();
    let mut from = 0;
    loop {
        let mut asked = Regions {
            entries: entries.as_mut_ptr() as u64,
            capacity: entries.len() as u64,
            from,
            count: 0,
            total: 0,
        };
        // SAFETY: this is the call's own struct, of the ABI checked above. It points at `entries`, which has room for
        // `capacity` of them, and both outlive the call. Every bit pattern is a valid `Listed`.
        let answer = unsafe { libc::ioctl(control.as_raw_fd(), LIST as _, &raw mut asked) };
        if answer < 0 {
            return Err(std::io::Error::last_os_error()).context("asking Virtax's kernel module for its regions");
        }
        let count = asked.count.min(entries.len() as u64);
        for one in &entries[..count as usize] {
            if let Some(machine) = machine_of(&one.own) {
                // What was put away on the server's own disk goes with the server too.
                *pages.entry(machine).or_default() += one.held + one.away;
            }
        }
        from += count;
        if count == 0 || from >= asked.total {
            break;
        }
    }
    // Virtax's pages are of 4 KiB on x86-64 and arm64.
    Ok(pages.into_iter().map(|(id, pages)| (id, pages.div_ceil(256))).collect())
}

#[cfg(not(target_os = "linux"))]
pub fn unsaved() -> anyhow::Result<BTreeMap<String, u64>> {
    anyhow::bail!("only a worker can say what is unsaved")
}

/// All that this server's own network devices have sent, in MiB. Those of its machines are not among them.
pub fn sent_mib() -> Option<f64> {
    let devices = std::fs::read_dir("/sys/class/net").ok()?.flatten();
    let sent: Vec<u64> = devices
        .map(|device| device.path())
        .filter(|device| device.join("device").exists())
        .filter_map(|device| {
            std::fs::read_to_string(device.join("statistics/tx_bytes"))
                .ok()?
                .trim()
                .parse()
                .ok()
        })
        .collect();
    (!sent.is_empty()).then(|| sent.iter().sum::<u64>() as f64 / f64::from(1 << 20))
}

/// The time this server's processors have had so far, and how much of it nobody used, from `/proc/stat`.
pub fn processor_time() -> Option<(u64, u64)> {
    times_of(&std::fs::read_to_string("/proc/stat").ok()?)
}

/// How many programs ran or waited to run over the last minute, for each processor.
pub fn load_each() -> Option<f64> {
    let said = std::fs::read_to_string("/proc/loadavg").ok()?;
    let load: f64 = said.split_whitespace().next()?.parse().ok()?;
    Some(load / std::thread::available_parallelism().ok()?.get() as f64)
}

fn times_of(stat: &str) -> Option<(u64, u64)> {
    let mut words = stat.lines().next()?.split_whitespace();
    if words.next()? != "cpu" {
        return None;
    }
    // The first eight: what guests had is counted among them already.
    let times: Vec<u64> = words.take(8).map_while(|word| word.parse().ok()).collect();
    (times.len() == 8).then(|| (times.iter().sum(), times[3] + times[4]))
}

/// The part of this server's memory that it could still give out, from 0 to 1.
pub fn memory_left() -> Option<f64> {
    left_of(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

fn left_of(meminfo: &str) -> Option<f64> {
    let of = |name: &str| -> Option<f64> {
        let line = meminfo.lines().find_map(|line| line.strip_prefix(name))?;
        line.trim().strip_suffix("kB")?.trim().parse().ok()
    };
    Some(of("MemAvailable:")? / of("MemTotal:").filter(|total| *total > 0.0)?)
}

/// A machine's own layer is named after it: `mch_4e6a7d2cf02b0871073c.18f5b9f4d1542507`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn machine_of(layer: &[u8]) -> Option<String> {
    let end = layer.iter().position(|byte| *byte == 0).unwrap_or(layer.len());
    let (machine, _) = std::str::from_utf8(&layer[..end]).ok()?.rsplit_once('.')?;
    (!machine.is_empty()).then(|| machine.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{left_of, machine_of, times_of};

    #[test]
    fn the_processors_time_is_read() {
        assert_eq!(times_of("cpu  10 0 20 60 5 0 5 0 9 0\ncpu0 1\n"), Some((100, 65)));
        assert_eq!(times_of("cpu 1 2 3\n"), None);
        assert_eq!(times_of(""), None);
    }

    #[test]
    fn the_memory_that_is_left_is_read() {
        assert_eq!(
            left_of("MemTotal:  8000 kB\nMemFree: 1 kB\nMemAvailable:   2000 kB\n"),
            Some(0.25)
        );
        assert_eq!(left_of("MemTotal: 0 kB\nMemAvailable: 0 kB\n"), None);
        assert_eq!(left_of(""), None);
    }

    #[test]
    fn a_layer_says_whose_it_is() {
        let mut name = [0; 64];
        name[..15].copy_from_slice(b"mch_4e6a.18f5b9");
        assert_eq!(machine_of(&name).as_deref(), Some("mch_4e6a"));
        assert_eq!(machine_of(b"region-137\0\0"), None);
        assert_eq!(machine_of(&[0; 64]), None);
        assert_eq!(machine_of(&[0xff; 64]), None);
    }
}
