//! Waits for a cloud's notice with bozo's own code, and says when it came and what it leaves. It needs no cluster, so
//! it shows on any small spot server whether bozo hears its cloud: `notice aws`, or `notice google 120`.

use std::time::{Duration, SystemTime};

use bozo::notice::{Source, Watch};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut asked = std::env::args().skip(1);
    let source = match asked.next().as_deref() {
        Some("aws") => Source::Aws {
            at: "http://169.254.169.254".into(),
        },
        Some("google") => Source::Google {
            at: "http://metadata.google.internal".into(),
            leaves: Duration::from_secs(asked.next().map_or(Ok(30), |leaves| leaves.parse())?),
        },
        _ => anyhow::bail!("whose notice? aws, or google and the seconds that it leaves"),
    };
    let mut watch = Watch::new(source)?;
    let now = || humantime::format_rfc3339_millis(SystemTime::now());
    println!("{} listening", now());
    loop {
        match watch.look().await {
            Ok(Some(left)) => println!("{} NOTICE, {:.1} s are left", now(), left.as_secs_f64()),
            Ok(None) => {}
            Err(error) => println!("{} cannot look: {error:#}", now()),
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
