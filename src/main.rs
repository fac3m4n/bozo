use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use bozo::agent::{self, Said};
use bozo::notice::Source;
use bozo::rescue::{Event, Settings, rescue};
use bozo::virtax::Virtax;
use clap::{Args, Parser, Subcommand, ValueEnum};

/// Gets every running Virtax machine off a server before the cloud takes the server back.
///
/// It finds the cluster as vx does, by VIRTAX_API and VIRTAX_API_KEY.
#[derive(Parser)]
#[command(version)]
struct Asked {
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
        #[command(flatten)]
        how: How,
    },
    /// Run on a worker: wait for its cloud's notice, rescue its machines then, and wake machines that a server which
    /// is gone left asleep.
    Agent {
        /// Whose notice to wait for.
        #[arg(long, value_enum)]
        cloud: Cloud,
        /// This worker's name. Found by its address, unless given.
        #[arg(long)]
        worker: Option<String>,
        /// With `--cloud file`: the file that is the notice. It holds how many seconds are left, or a time.
        #[arg(long, default_value = "/run/bozo/notice")]
        file: PathBuf,
        /// With `--cloud google`: how long a notice leaves. Google does not say it.
        #[arg(long, default_value = "30s", value_parser = humantime::parse_duration)]
        leaves: Duration,
        /// Another address of the metadata service.
        #[arg(long)]
        metadata: Option<String>,
        #[command(flatten)]
        how: How,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Cloud {
    Aws,
    Google,
    File,
}

#[derive(Args, Clone)]
struct How {
    /// How fast the server saves memory to the pool, in MiB a second, all machines together.
    #[arg(long, value_parser = rate)]
    save_rate: Option<f64>,
    /// How fast the server sends memory to other servers, in MiB a second, until bozo has timed it.
    #[arg(long, value_parser = rate)]
    send_rate: Option<f64>,
    /// How long to go on trying to wake what sleeps, once the server is empty.
    #[arg(long, value_parser = humantime::parse_duration)]
    wake_for: Option<Duration>,
}

fn rate(said: &str) -> Result<f64, String> {
    match said.parse::<f64>() {
        Ok(rate) if rate.is_finite() && rate > 0.0 => Ok(rate),
        _ => Err("a rate is a number more than 0".into()),
    }
}

impl How {
    fn settings(&self, notice: Duration) -> Settings {
        let mut settings = Settings::new(notice);
        settings.save_mib_s = self.save_rate.unwrap_or(settings.save_mib_s);
        settings.send_mib_s = self.send_rate.unwrap_or(settings.send_mib_s);
        settings.wake_for = self.wake_for.unwrap_or(settings.wake_for);
        settings
    }
}

fn step(at: f64, event: &Event) {
    let mut line = serde_json::to_value(event).unwrap_or_default();
    line["at_s"] = serde_json::json!((at * 1000.0).round() / 1000.0);
    eprintln!("{line}");
}

#[tokio::main]
async fn main() -> anyhow::Result<ExitCode> {
    match Asked::parse().what {
        What::Rescue { worker, notice, how } => {
            let cluster = Virtax::from_env().await?;
            let report = rescue(&cluster, &worker, &how.settings(notice), |at, event| step(at, &event)).await?;
            println!("{}", serde_json::to_string(&report)?);
            Ok(if report.lost.is_empty() && report.stopped.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        What::Agent {
            cloud,
            worker,
            file,
            leaves,
            metadata,
            how,
        } => {
            let cluster = Virtax::from_env().await?;
            let worker = match worker {
                Some(worker) => worker,
                None => cluster.this_worker().await?,
            };
            let source = match cloud {
                Cloud::Aws => Source::Aws {
                    at: metadata.unwrap_or_else(|| "http://169.254.169.254".into()),
                },
                Cloud::Google => Source::Google {
                    at: metadata.unwrap_or_else(|| "http://metadata.google.internal".into()),
                    leaves,
                },
                Cloud::File => Source::File(file),
            };
            eprintln!("bozo looks after {worker}");
            agent::run(
                cluster,
                worker,
                source,
                move |left| how.settings(left),
                |said| match said {
                    Said::Notice(left) => eprintln!("the server is taken back in {:.0} s", left.as_secs_f64()),
                    Said::Step(at, event) => step(at, &event),
                    Said::Ended(report) => eprintln!("{}", serde_json::to_string(&report).unwrap_or_default()),
                    Said::Woken(machines) => eprintln!("woke what another server left asleep: {}", machines.join(", ")),
                    Said::Trouble(why) => eprintln!("{why}"),
                },
            )
            .await?;
            Ok(ExitCode::SUCCESS)
        }
    }
}
