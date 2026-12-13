//! R&C2 has a separate field and presentation thread. Let retail finish its
//! mode-8 transaction under the reveal, then hold gameplay for the tail.
//! Ordinary mastery levels have no retail scene and hold from the start.
mod catalog;
mod induction;
mod legacy;
pub(crate) mod models;
mod parts;
mod progression;
use rac_engine::viewer::{
    reveal::{self, Pattern},
    Gpu,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
struct Award {
    slot: u32,
    class: u32,
    name: &'static str,
    levels: [u8; 2],
}
impl Award {
    fn pattern(self) -> Pattern {
        match self.slot {
            24 | 27 | 41 | 44 => Pattern::Matrix,
            12 | 17 | 25 | 32 | 37 | 42 | 53 => Pattern::Shell,
            10 => Pattern::Wrench,
            9 | 18 | 22 | 28 | 31 | 43 | 45 => Pattern::Fan,
            _ => Pattern::Axial,
        }
    }
}

struct Playing {
    award: Award,
    start: Instant,
    field: u64,
    scene: bool,
    frames: u32,
    capture: bool,
}
#[derive(Default)]
pub(crate) struct Channel {
    active: AtomicBool,
    show: Mutex<Option<Playing>>,
}

#[derive(Default)]
pub(crate) struct Watch {
    tracker: progression::Tracker,
    capture: Option<bool>,
}
impl Watch {
    pub fn observe(
        &mut self,
        channel: &Channel,
        ram: &[u8],
        field: u64,
        lockstep: bool,
        visible: bool,
        audio: Option<&mut rac_engine::audio::Audio>,
    ) {
        let capture = lockstep
            && *self
                .capture
                .get_or_insert_with(|| std::env::var_os("RAC2_UPGRADE_CAPTURE").is_some());
        if lockstep && !capture {
            return;
        }
        let mode = crate::omni_bind::mode(ram);
        let level = crate::modern_grid::rd(ram, ee_oracle::rc2::level_addr() as u32) as i32;
        self.tracker.field(ram, field, level, mode);
        if !visible || !crate::modern_open::modern() || crate::movie::playing() {
            self.tracker.discard();
        }
        if channel.active.load(Ordering::Acquire) {
            let mut slot = channel.show.lock().unwrap();
            if let Some(run) = slot.as_mut() {
                if mode == Some(0) {
                    run.scene = false;
                }
                if !capture && run.start.elapsed().as_secs_f32() >= reveal::DURATION {
                    *slot = None;
                    channel.active.store(false, Ordering::Release);
                }
                return;
            }
        }
        if !matches!(mode, Some(0 | 8)) { return; }
        let Some(award) = self.tracker.next() else { return };
        let scene = mode == Some(8);
        eprintln!(
            "upgrade: {} {} -> {} class {:#x} field {field} scene {scene}",
            award.name, award.levels[0], award.levels[1], award.class
        );
        if let Some(audio) = audio {
            let sfx = crate::modern_grid::rd(ram, crate::disc_usa::va(0x1a7c28));
            reveal::play_cue(audio, award.pattern(), crate::movie::movie_gain(sfx));
        }
        *channel.show.lock().unwrap() = Some(Playing {
            award,
            start: Instant::now(),
            field,
            scene,
            frames: 0,
            capture,
        });
        channel.active.store(true, Ordering::Release);
    }
}

#[derive(Default)]
pub(crate) struct Frame {
    pub hold: bool,
    pub path: Option<String>,
}
impl Frame {
    pub fn save(&self, img: Option<&rac_engine::render::Image>) {
        if let (Some(path), Some(img)) = (&self.path, img) {
            if let Err(e) = std::fs::write(path, rac_engine::render::png(img)) {
                eprintln!("{path}: {e}");
            }
        }
    }
}
impl Channel {
    // The live game thread never waits for a redraw or an input event.
    // Even a minimized window can only hold until the animation deadline.
    pub fn wait(&self, quit: &AtomicBool) {
        if !self.active.load(Ordering::Acquire) {
            return;
        }
        let end = {
            let slot = self.show.lock().unwrap();
            let Some(run) = slot.as_ref().filter(|s| !s.scene && !s.capture) else {
                return;
            };
            run.start + Duration::from_secs_f32(reveal::DURATION)
        };
        while self.active.load(Ordering::Acquire) && !quit.load(Ordering::Relaxed) {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            std::thread::sleep(left.min(Duration::from_millis(8)));
        }
        // Discard motion accumulated while the simulation was held.
        crate::modcam_ui::ui_release();
    }

    pub fn frame(&self, g: &mut Gpu, models: &models::Bank, done: u64, dir: Option<&str>) -> Frame {
        if !self.active.load(Ordering::Acquire) {
            reveal::dismiss();
            return Frame::default();
        }
        let mut slot = self.show.lock().unwrap();
        let Some(run) = slot.as_mut() else {
            reveal::dismiss();
            return Frame::default();
        };
        if done < run.field {
            return Frame::default();
        }
        let a = run.award;
        let t = if run.capture {
            run.frames as f32 / 60.
        } else {
            run.start.elapsed().as_secs_f32()
        };
        if t < reveal::DURATION {
            if let Some(id) = models.prepare(g, a.class) {
                reveal::present(
                    id,
                    a.name,
                    a.levels,
                    |[x, y, z]| [-y, x, z],
                    t,
                    || parts::assembly(a.slot, a.levels[1], a.pattern()),
                );
                let path = dir
                    .filter(|_| run.capture)
                    .map(|d| format!("{d}/up_{:05}_{:03}.png", run.field, run.frames));
                run.frames += 1;
                return Frame {
                    hold: run.capture && !run.scene,
                    path,
                };
            }
            eprintln!("upgrade: no preview for {}", a.name);
        }
        *slot = None;
        self.active.store(false, Ordering::Release);
        reveal::dismiss();
        Frame::default()
    }
}
