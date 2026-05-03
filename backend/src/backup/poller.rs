use std::path::Path;
use std::sync::Arc;
use tokio::sync::Notify;

/// Polls a directory at a fixed interval, triggering a scan
pub struct Poller {
    interval_secs: u64,
    path: std::path::PathBuf,
    notify: Arc<Notify>,
}

impl Poller {
    pub fn new(path: &Path, interval_secs: u64, notify: Arc<Notify>) -> Self {
        Self {
            interval_secs,
            path: path.to_path_buf(),
            notify,
        }
    }

    pub async fn run(&self, cancel: tokio_util::sync::CancellationToken) {
        let mut interval = tokio::time::interval(
            tokio::time::Duration::from_secs(self.interval_secs),
        );
        interval.tick().await; // Skip first immediate tick

        loop {
            tokio::select! {
                _ = cancel.cancelled() => break,
                _ = interval.tick() => {
                    if self.path.exists() {
                        self.notify.notify_one();
                    }
                }
            }
        }
    }
}
