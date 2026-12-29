use std::process::ExitCode;
use std::time::Duration;

use bozo::rescue::{Settings, rescue};
use bozo::virtax::Virtax;
use clap::{Parser, Subcommand};

/// Gets every running Virtax machine off a server before the cloud takes the server back.
#[derive(Parser)]
#[command(version)]
struct Said {
    #[command(subcommand)]
    what: What,
}

#[derive(Subcommand)]
enum What {
    /// Empty a worker now, by a deadline. Says each step as a line of JSON on standard error, and how it ended on
    /// standard output. Exits with 1 when a machine was lost or stopped.
    Rescue {
        worker: String,
        /// The time until the server is gone.
        #[arg(long, value_parser = humantime::parse_duration)]
        notice: Duration,
        /// How fast the server saves memory to the pool, in MiB a second, all machines together.
        #[arg(long)]
        save_rate: Option<f64>,
        /// How fast the server sends memory to other servers, in MiB a second, until bozo has timed it.
        #[arg(long)]
        send_rate: Option<f64>,
        /// How long to go on trying to wake what sleeps, once the server is empty.
        #[arg(long, value_parser = humantime::parse_duration)]
        wake_for: Option<Duration>,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<ExitCode> {
    let What::Rescue {
        worker,
        notice,
        save_rate,
        send_rate,
        wake_for,
    } = Said::parse().what;
    let mut settings = Settings::new(notice);
    if let Some(rate) = save_rate {
        anyhow::ensure!(rate.is_finite() && rate > 0.0, "--save-rate must be more than 0");
        settings.save_mib_s = rate;
    }
    if let Some(rate) = send_rate {
        anyhow::ensure!(rate.is_finite() && rate > 0.0, "--send-rate must be more than 0");
        settings.send_mib_s = rate;
    }
    if let Some(wake_for) = wake_for {
        settings.wake_for = wake_for;
    }
    let cluster = Virtax::from_env().await?;
    let report = rescue(&cluster, &worker, &settings, |at, event| {
        let mut line = serde_json::to_value(&event).unwrap_or_default();
        line["at_s"] = serde_json::json!((at * 1000.0).round() / 1000.0);
        eprintln!("{line}");
    })
    .await?;
    println!("{}", serde_json::to_string(&report)?);
    Ok(if report.lost.is_empty() && report.stopped.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
