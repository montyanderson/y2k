//! Scan-prepared, upload-ready covers. The GPU atlas is a separate, smaller working set.
use super::{Art, Job, Key};
use std::{collections::HashMap, sync::Arc};

const COVER_BYTES: usize = reborn_graphics::THUMB_SIZE * reborn_graphics::THUMB_SIZE * 4;

/// Budget a quarter of the memory available after replacing the old cover cache.
pub(super) fn capacity(reclaimable: usize) -> usize {
    slots(reborn_platform::available_memory_kib(), reclaimable)
}

fn slots(available: usize, reclaimable: usize) -> usize {
    (available / (COVER_BYTES / 1024) + reclaimable) / 4
}

#[derive(Default)]
pub(super) struct Covers {
    capacity: usize,
    clock: u64,
    entries: HashMap<u64, Entry>,
}

struct Entry {
    key: Key,
    rgba: Arc<[u8]>,
    used: u64,
}

impl Covers {
    pub(super) fn reset(&mut self, slots: usize) {
        self.entries.clear();
        self.capacity = slots;
    }

    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(super) fn enabled(&self) -> bool {
        self.capacity != 0
    }

    pub(super) fn has_room(&self) -> bool {
        self.entries.len() < self.capacity
    }

    pub(super) fn get(&mut self, job: &Job) -> Option<Arc<[u8]>> {
        let Art::Track(key) = &job.art else {
            return None;
        };
        let entry = self.entries.get_mut(&job.thumb).filter(|e| &e.key == key)?;
        self.clock = self.clock.wrapping_add(1);
        entry.used = self.clock;
        Some(Arc::clone(&entry.rgba))
    }

    pub(super) fn insert(&mut self, job: &Job, rgba: Arc<[u8]>, visible: bool) {
        let Art::Track(key) = &job.art else { return };
        if self.capacity == 0 {
            return;
        }
        if !self.has_room() && !self.entries.contains_key(&job.thumb) {
            if !visible {
                return;
            }
            if let Some((&oldest, _)) = self.entries.iter().min_by_key(|(_, e)| e.used) {
                self.entries.remove(&oldest);
            }
        }
        self.clock = self.clock.wrapping_add(1);
        self.entries.insert(
            job.thumb,
            Entry {
                key: key.clone(),
                rgba,
                used: self.clock,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visible_albums_replace_the_least_recent_cover_and_revisions_must_match() {
        use super::super::Key;
        use reborn_core::Track;
        use std::path::{Path, PathBuf};
        let job = |thumb, mtime| Job {
            thumb,
            art: Key::new(
                &Track {
                    mtime,
                    ..Default::default()
                },
                None,
                Path::new("/music"),
            )
            .into(),
            cache: PathBuf::new(),
        };
        let mut covers = Covers::default();
        covers.reset(2);
        let pixels = Arc::<[u8]>::from([0, 0, 0, 255]);
        covers.insert(&job(1, 1), pixels.clone(), false);
        covers.insert(&job(2, 1), pixels.clone(), false);
        assert!(covers.get(&job(1, 1)).is_some());
        assert!(covers.get(&job(1, 2)).is_none());
        covers.insert(&job(3, 1), pixels.clone(), false);
        assert!(covers.get(&job(3, 1)).is_none());
        covers.insert(&job(3, 1), pixels, true);
        assert!(covers.get(&job(2, 1)).is_none());
        assert!(covers.get(&job(1, 1)).is_some());
        assert!(covers.get(&job(3, 1)).is_some());
        covers.reset(0);
        assert!(covers.get(&job(3, 1)).is_none());
    }

    #[test]
    fn cache_budget_leaves_room_for_playback_and_reuses_its_previous_allocation() {
        assert_eq!(slots(131072, 0), 512);
        assert_eq!(slots(32768, 0), 128);
        assert_eq!(slots(524288, 0), 2048);
        assert_eq!(slots(98304, 512), 512);
        assert_eq!(slots(0, 0), 0);
    }
}
