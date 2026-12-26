//! Files a device hands out: packet captures and tech-support files.

use crate::client::{Client, JobStatus};
use crate::error::{Error, Result};
use std::io::Write;
use std::time::Duration;

/// A capture grows to 200 MB at most, with its second half in a file of its own.
const CAPTURE_LIMIT: u64 = 512 << 20;
const SUPPORT_LIMIT: u64 = 4 << 30;

impl Client {
    /// Names of the captures that were made with packet filters.
    pub async fn captures(&self) -> Result<Vec<String>> {
        let reply = self.send(&[("type", "export"), ("category", "filters-pcap")], true).await?;
        let files = reply.result().descend().filter(|n| n.tag() == "file" && !n.has_children());
        let mut out: Vec<String> = files.map(|n| n.text().trim_start_matches('/').to_owned()).collect();
        out.retain(|n| !n.is_empty());
        Ok(out)
    }

    /// One of them, as the pcap file it is.
    pub async fn capture(&self, name: &str) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        let form = [("type", "export"), ("category", "filters-pcap"), ("from", name)];
        self.download(&form, &mut out, CAPTURE_LIMIT, |_, _| ()).await?;
        Ok(out)
    }

    /// Has a tech-support file made, which takes minutes, and writes it to
    /// `out`. `made` hears of the device's progress, `sent` of the transfer.
    pub async fn support_file(
        &self,
        out: &mut (dyn Write + Send),
        mut made: impl FnMut(&JobStatus) + Send,
        sent: impl FnMut(u64, Option<u64>) + Send,
    ) -> Result<()> {
        const FORM: [(&str, &str); 2] = [("type", "export"), ("category", "tech-support")];
        let started = self.send(&FORM, false).await?;
        let id: u64 = started
            .result()
            .parse_at("job")
            .ok_or_else(|| Error::Malformed("the device did not start to collect".into()))?;
        let id = id.to_string();
        let form = |action: &'static str| [FORM[0], FORM[1], ("action", action), ("job-id", id.as_str())];
        let mut pause = Duration::from_millis(500);
        // Large devices take their time, but not for ever.
        for _ in 0..720 {
            tokio::time::sleep(pause).await;
            pause = (pause * 3 / 2).min(Duration::from_secs(5));
            let reply = match self.send(&form("status"), true).await {
                Err(e) if e.is_transient() => continue,
                other => other?,
            };
            let Some(job) = reply.result().child("job").and_then(JobStatus::parse) else { continue };
            made(&job);
            if job.done && job.result == "FAIL" {
                return Err(Error::Job { id: job.id, message: job.details.join(" ") });
            }
            if job.done {
                return self.download(&form("get"), out, SUPPORT_LIMIT, sent).await;
            }
        }
        let _ = self.send(&form("finish"), true).await;
        Err(Error::Timeout { host: self.endpoint().to_string(), seconds: 3600 })
    }
}
