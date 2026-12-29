//! Hearing that a cloud takes the server back.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use serde::Deserialize;

/// Where a notice comes from.
#[derive(Clone, Debug)]
pub enum Source {
    /// The metadata service of an EC2 instance, at its usual address or another one.
    Aws { at: String },
    /// The metadata server of a Compute Engine VM. It says that the VM is taken back, but not when, so how long that
    /// leaves is given here: 30 s, or more when the VM was made with a preemption notice of its own.
    Google { at: String, leaves: Duration },
    /// A file that somebody makes, holding a number of seconds or a time. It is removed once it is read.
    File(PathBuf),
}

/// The longest any cloud gives. A time further off is a clock that is wrong, and is not relied on.
const LONGEST: Duration = Duration::from_secs(120);

#[derive(Debug)]
pub struct Watch {
    source: Source,
    http: reqwest::Client,
    /// The time of the notice already told of, so that it is told once.
    told: Option<SystemTime>,
}

#[derive(Deserialize)]
struct InstanceAction {
    action: String,
    time: String,
}

impl Watch {
    pub fn new(source: Source) -> anyhow::Result<Self> {
        // Never through a proxy: the metadata service is this host's own.
        let http = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(1))
            .build()?;
        Ok(Self {
            source,
            http,
            told: None,
        })
    }

    /// Looks once: the time that is left, when there is a notice that was not told of yet.
    pub async fn look(&mut self) -> anyhow::Result<Option<Duration>> {
        let Some(at) = self.read().await? else { return Ok(None) };
        if self.told == Some(at) {
            return Ok(None);
        }
        self.told = Some(at);
        Ok(Some(
            at.duration_since(SystemTime::now())
                .unwrap_or(Duration::ZERO)
                .min(LONGEST),
        ))
    }

    async fn read(&self) -> anyhow::Result<Option<SystemTime>> {
        match &self.source {
            Source::Aws { at } => self.aws(at).await,
            Source::Google { at, leaves } => {
                let said = self
                    .http
                    .get(format!("{at}/computeMetadata/v1/instance/preempted"))
                    .header("Metadata-Flavor", "Google")
                    .send()
                    .await?
                    .error_for_status()?
                    .text()
                    .await?;
                // It stays TRUE until the end, and is told of once.
                Ok((said.trim() == "TRUE").then(|| self.told.unwrap_or_else(|| SystemTime::now() + *leaves)))
            }
            Source::File(path) => {
                let said = match tokio::fs::read_to_string(path).await {
                    Ok(said) => said,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                    Err(error) => return Err(error.into()),
                };
                tokio::fs::remove_file(path).await?;
                Ok(Some(time_in(said.trim())?))
            }
        }
    }

    async fn aws(&self, at: &str) -> anyhow::Result<Option<SystemTime>> {
        let token = self
            .http
            .put(format!("{at}/latest/api/token"))
            .header("X-aws-ec2-metadata-token-ttl-seconds", "60")
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        let answer = self
            .http
            .get(format!("{at}/latest/meta-data/spot/instance-action"))
            .header("X-aws-ec2-metadata-token", token)
            .send()
            .await?;
        if answer.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let said: InstanceAction = serde_json::from_str(&answer.error_for_status()?.text().await?)?;
        // EC2 hibernates the instance itself at once then, and brings its memory back later.
        if said.action == "hibernate" {
            return Ok(None);
        }
        Ok(Some(humantime::parse_rfc3339(&said.time)?))
    }
}

fn time_in(said: &str) -> anyhow::Result<SystemTime> {
    match said.parse::<u64>() {
        Ok(seconds) => Ok(SystemTime::now() + Duration::from_secs(seconds)),
        Err(_) => Ok(humantime::parse_rfc3339(said)?),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    /// A metadata service that answers `path` with what `said` holds, and 404 while that is nothing. It wants a token
    /// for a GET, as EC2's does, or Google's header.
    async fn metadata(path: &'static str, said: Arc<Mutex<Option<String>>>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut asked = vec![0; 4096];
                let length = stream.read(&mut asked).await.unwrap();
                let asked = String::from_utf8_lossy(&asked[..length]).to_lowercase();
                let known =
                    asked.contains("x-aws-ec2-metadata-token: sesame") || asked.contains("metadata-flavor: google");
                let said = said.lock().unwrap().clone();
                let (status, body) = match said {
                    _ if asked.starts_with("put /latest/api/token") => ("200 OK", "sesame".to_owned()),
                    _ if !known => ("401 Unauthorized", String::new()),
                    Some(said) if asked.starts_with(&format!("get {path}")) => ("200 OK", said),
                    _ => ("404 Not Found", String::new()),
                };
                let answer = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(answer.as_bytes()).await.unwrap();
            }
        });
        at
    }

    #[tokio::test]
    async fn an_ec2_notice_is_told_once_with_the_time_it_leaves() {
        let said = Arc::new(Mutex::new(None));
        let at = metadata("/latest/meta-data/spot/instance-action", said.clone()).await;
        let mut watch = Watch::new(Source::Aws { at }).unwrap();
        assert_eq!(watch.look().await.unwrap(), None);
        let time = humantime::format_rfc3339_seconds(SystemTime::now() + Duration::from_secs(100));
        *said.lock().unwrap() = Some(format!(r#"{{"action": "terminate", "time": "{time}"}}"#));
        let left = watch.look().await.unwrap().unwrap();
        assert!((97..=100).contains(&left.as_secs()), "{left:?}");
        assert_eq!(watch.look().await.unwrap(), None);
    }

    #[tokio::test]
    async fn an_instance_that_ec2_hibernates_itself_is_left_alone() {
        let said = Arc::new(Mutex::new(Some(
            r#"{"action": "hibernate", "time": "2027-01-01T00:00:00Z"}"#.to_owned(),
        )));
        let at = metadata("/latest/meta-data/spot/instance-action", said).await;
        assert_eq!(Watch::new(Source::Aws { at }).unwrap().look().await.unwrap(), None);
    }

    #[tokio::test]
    async fn a_google_notice_is_told_once() {
        let said = Arc::new(Mutex::new(Some("FALSE".to_owned())));
        let at = metadata("/computemetadata/v1/instance/preempted", said.clone()).await;
        let mut watch = Watch::new(Source::Google {
            at,
            leaves: Duration::from_secs(30),
        })
        .unwrap();
        assert_eq!(watch.look().await.unwrap(), None);
        *said.lock().unwrap() = Some("TRUE\n".to_owned());
        assert!(watch.look().await.unwrap().is_some_and(|left| left.as_secs() >= 28));
        assert_eq!(watch.look().await.unwrap(), None);
    }

    #[tokio::test]
    async fn a_file_is_a_notice_and_is_used_up() {
        let path = std::env::temp_dir().join(format!("bozo-notice-{}", std::process::id()));
        let mut watch = Watch::new(Source::File(path.clone())).unwrap();
        assert_eq!(watch.look().await.unwrap(), None);
        std::fs::write(&path, "45\n").unwrap();
        assert!(
            watch
                .look()
                .await
                .unwrap()
                .is_some_and(|left| (43..=45).contains(&left.as_secs()))
        );
        assert!(!path.exists());
        assert_eq!(watch.look().await.unwrap(), None);
    }

    #[tokio::test]
    async fn a_time_that_has_passed_leaves_nothing_and_one_too_far_off_is_not_believed() {
        let path = std::env::temp_dir().join(format!("bozo-times-{}", std::process::id()));
        for (said, left) in [
            ("2020-01-01T00:00:00Z", Duration::ZERO),
            ("2100-01-01T00:00:00Z", LONGEST),
        ] {
            std::fs::write(&path, said).unwrap();
            assert_eq!(
                Watch::new(Source::File(path.clone())).unwrap().look().await.unwrap(),
                Some(left)
            );
        }
    }
}
