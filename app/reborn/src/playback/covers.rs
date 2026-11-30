//! Now Playing covers are read on a worker so a slow image or cache cannot starve the PCM sink.
use super::*;
use reborn_platform::storage::TrackClaim;
use std::path::Path;

pub(super) struct Request {
    pub generation: u64,
    pub entry: QueueEntryId,
    pub track_id: i64,
    pub file: TrackClaim,
    pub cache_name: String,
    pub embedded: bool,
    pub cancel: Cancel,
}

/// Keep only the most recently requested sleeve while another one is being decoded.
pub(super) struct Worker {
    next: Arc<Mutex<Option<Request>>>,
    wake: SyncSender<()>,
    pub(super) reading: Arc<AtomicBool>,
}
impl Worker {
    pub(super) fn spawn(
        events: SyncSender<PlaybackEvent>,
        load: impl Fn(&Request) -> Option<Vec<u8>> + Send + 'static,
    ) -> Result<Self, String> {
        let reading = Arc::new(AtomicBool::new(false));
        let active = Arc::clone(&reading);
        let next = Arc::new(Mutex::new(None::<Request>));
        let pending = Arc::clone(&next);
        let (wake, receiver) = sync_channel(1);
        thread::Builder::new()
            .name("playing-cover".into())
            .spawn(move || {
                while receiver.recv().is_ok() {
                    let job = pending.lock().ok().and_then(|mut next| next.take());
                    let Some(job) = job else { continue };
                    active.store(true, Ordering::Release);
                    let bytes = if job.cancel.is_cancelled() {
                        None
                    } else {
                        load(&job)
                    };
                    active.store(false, Ordering::Release);
                    if let Some(bytes) = bytes.filter(|_| !job.cancel.is_cancelled()) {
                        emit_artwork(&events, job.generation, job.entry, job.track_id, bytes);
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            next,
            wake,
            reading,
        })
    }

    pub(super) fn request(&self, job: Request) {
        if let Ok(mut next) = self.next.lock() {
            *next = Some(job);
            let _ = self.wake.try_send(());
        }
    }
}

impl Request {
    pub(super) fn load(&self, cache: &Path) -> Option<Vec<u8>> {
        let file = self.file.reopen()?;
        let bytes = self.picture(cache, &file)?;
        file.is_current().then_some(bytes)
    }
    fn picture(
        &self,
        cache: &Path,
        file: &reborn_platform::storage::PinnedTrack,
    ) -> Option<Vec<u8>> {
        if let Ok(bytes) = pinned_folder_artwork(file) {
            return Some(bytes);
        }
        if !self.embedded || self.cancel.is_cancelled() {
            return None;
        }
        let path = cache.join(&self.cache_name);
        if std::fs::metadata(&path).is_ok_and(|m| m.len() == ART_BYTES as u64) {
            if let Ok(bytes) = std::fs::read(&path) {
                if bytes.len() == ART_BYTES {
                    return Some(bytes);
                }
            }
        }
        let mut media = reborn_media::MediaFile::open(file.path(), self.cancel.clone()).ok()?;
        let bytes = media.artwork(ART_SIZE as u32).ok()?;
        if !self.cancel.is_cancelled() && self.file.is_current() {
            let _ = std::fs::create_dir_all(cache);
            prune(cache);
            let _ = reborn_core::atomic_write(&path, &bytes);
        }
        Some(bytes)
    }
}

fn prune(cache: &Path) {
    let Ok(entries) = std::fs::read_dir(cache) else {
        return;
    };
    let mut files: Vec<_> = entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "rgba"))
        .collect();
    let remove = files.len().saturating_sub(63);
    if remove > 0 {
        files.sort_by_cached_key(|e| e.metadata().and_then(|m| m.modified()).ok());
        for file in files.into_iter().take(remove) {
            let _ = std::fs::remove_file(file.path());
        }
    }
}
