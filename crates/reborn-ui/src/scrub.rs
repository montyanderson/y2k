//! Now Playing's wheel scrubber. Playback continues until the listener confirms a position.
use crate::{
    canvas::Canvas, components, text::Face, theme::color, Action, AppModel, Effect, Screen, Ui,
};
use reborn_core::{QueueEntryId, Track};

#[derive(Clone, Copy)]
pub(crate) struct Scrub {
    entry: QueueEntryId,
    generation: u64,
    start: u64,
    target: u64,
}

impl Ui {
    fn scrub_screen(&self, m: &AppModel) -> bool {
        m.screen == Screen::NowPlaying
            && !m.screen_off
            && m.navigation.modal.is_none()
            && self.alert.is_none()
            && self.pairing.is_none()
            && self.keyboard.is_none()
            && !self.update_run
            && !matches!(
                m.platform.busy,
                Some(crate::PlatformTask::UpdateApply | crate::PlatformTask::UpdateRollback)
            )
            && m.platform.shutting_down.is_none()
    }

    pub(crate) fn start_scrub(&mut self, m: &mut AppModel, tracks: &[Track]) {
        if !self.scrub_screen(m) {
            return;
        }
        let Some((track, entry)) = m.current().zip(m.current_entry_id()) else {
            return;
        };
        if track.is_radio() || track.duration_ms == 0 {
            self.open_context(m, tracks);
            return;
        }
        let start = m.position_ms.min(track.duration_ms - 1);
        self.volume_until = None;
        self.scrub = Some(Scrub {
            entry,
            generation: m.generation,
            start,
            target: start,
        });
    }

    pub(crate) fn scrubbing(&self, m: &AppModel) -> bool {
        self.scrub.is_some_and(|s| {
            m.current_entry_id() == Some(s.entry)
                && m.generation == s.generation
                && self.scrub_screen(m)
        })
    }

    pub(crate) fn scrub_action(&mut self, m: &AppModel, action: Action) -> Option<Effect> {
        let active = self.scrubbing(m);
        let mut s = self.scrub.take()?;
        if !active {
            return None;
        }
        let duration = m.current()?.duration_ms;
        let (forward, speed) = match action {
            Action::WheelClockwise(n) => (true, n),
            Action::WheelCounterClockwise(n) => (false, n),
            Action::Select if s.target != s.start => return Some(Effect::SeekTo(s.target)),
            Action::Select | Action::Back => return Some(Effect::None),
            _ => return None,
        };
        // One second for a precise nudge. A sustained spin crosses long tracks in larger steps.
        let step = match speed {
            0 | 1 => 1000,
            2 => 3000,
            _ => (duration / 60).clamp(5000, 60_000),
        };
        s.target = if forward {
            s.target
                .saturating_add(step)
                .min(duration.saturating_sub(1))
        } else {
            s.target.saturating_sub(step)
        };
        self.scrub = Some(s);
        Some(Effect::None)
    }

    pub(crate) fn scrub_target(&self, m: &AppModel) -> Option<u64> {
        self.scrub.filter(|_| self.scrubbing(m)).map(|s| s.target)
    }

    pub(crate) fn draw_scrub(&self, c: &mut Canvas, m: &AppModel) {
        let Some(s) = self.scrub.filter(|_| self.scrubbing(m)) else {
            return;
        };
        let Some(track) = m.current() else { return };
        c.rect(0., 244., 480., 116., color::BG);
        c.rect(0., 244., 480., 1., color::RULE);
        c.text(20., 274., "Track Position", Face::S20, color::TEXT);
        let target = components::time(s.target);
        let length = components::time(track.duration_ms);
        c.text_right(
            460.,
            274.,
            &format!("{target} / {length}"),
            Face::S20,
            color::TEXT,
        );
        let fraction = components::progress(s.target, track.duration_ms);
        components::slider(c, 24., 300., 432., fraction, color::ACCENT, true);
        c.text_center(
            240.,
            339.,
            "Turn wheel  ·  Centre to seek  ·  Back to cancel",
            Face::R15,
            color::MUTED,
        );
    }
}
