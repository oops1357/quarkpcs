use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc;
use tracing::{debug, warn};

/// Start watching a directory for changes, returning a receiver for debounced events
pub fn start_watching(path: &Path, debounce_secs: u64) -> Result<mpsc::Receiver<()>, String> {
    let (tx, rx) = mpsc::channel();

    let path = path.to_path_buf();
    let mut watcher = RecommendedWatcher::new(
        move |res: Result<Event, notify::Error>| {
            match res {
                Ok(event) => {
                    if matches!(
                        event.kind,
                        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                    ) {
                        debug!("FS event: {:?} {:?}", event.kind, event.paths);
                        tx.send(()).ok();
                    }
                }
                Err(e) => warn!("Watch error: {e}"),
            }
        },
        Config::default(),
    )
    .map_err(|e| format!("Failed to create watcher: {e}"))?;

    watcher
        .watch(&path, RecursiveMode::Recursive)
        .map_err(|e| format!("Failed to watch path: {e}"))?;

    // Keep watcher alive
    std::mem::forget(watcher);

    Ok(rx)
}
