//! Pure, engine-free intro rules (unit-tested): the story timeline (shot
//! spans, crossfades, black cuts, subtitle timing), Ken Burns framing and the
//! sprite rectangle that keeps the view covered. Everything is a function of
//! real elapsed seconds, never of the render frame rate.

use super::script::{Exit, Framing, Shot};

/// Black before the first shot.
pub const LEAD_IN_BLACK: f32 = 1.0;
/// First shot fades in from black over this.
pub const FIRST_FADE: f32 = 1.0;
/// Overlap of consecutive shots.
pub const CROSSFADE: f32 = 0.8;
/// `ThroughBlack`: fade out, hold black, fade the next shot in.
pub const BLACK_OUT: f32 = 0.4;
pub const BLACK_HOLD: f32 = 0.3;
pub const BLACK_IN: f32 = 0.6;
/// `ToBlack` (last shot) fade-out.
pub const END_FADE: f32 = 1.5;
/// Reading speed rule for subtitle lines.
pub const READ_CPS: f32 = 17.0;
pub const READ_MIN: f32 = 1.5;
pub const READ_PAD: f32 = 0.4;
pub const LINE_GAP: f32 = 0.25;
pub const LINE_FADE: f32 = 0.2;
/// Quiet time after a shot's last line.
pub const LINE_TAIL: f32 = 0.4;
/// Punch-in: the last seconds of the shot, extra zoom factor, shake amplitude
/// in screen pixels.
pub const PUNCH_SECS: f32 = 1.2;
pub const PUNCH_ZOOM: f32 = 1.25;
pub const SHAKE_PX: f32 = 6.0;

/// Seconds a subtitle line stays on screen.
pub fn reading_secs(text: &str) -> f32 {
    (text.chars().count() as f32 / READ_CPS + READ_PAD).max(READ_MIN)
}

fn ramp(t: f32, from: f32, secs: f32) -> f32 {
    ((t - from) / secs).clamp(0.0, 1.0)
}

fn smoothstep(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn lerp(a: f32, b: f32, s: f32) -> f32 {
    a + (b - a) * s
}

/// Fade-in length of shot `i` (depends on how the previous shot exits).
fn entry_secs(shots: &[Shot], i: usize) -> f32 {
    match i.checked_sub(1).map(|p| shots[p].exit) {
        None => FIRST_FADE,
        Some(Exit::ThroughBlack) => BLACK_IN,
        Some(_) => CROSSFADE,
    }
}

/// One shot's place on the timeline (absolute seconds).
#[derive(Debug, Clone, PartialEq)]
pub struct ShotSpan {
    pub start: f32,
    pub end: f32,
    /// `(start, end)` of each subtitle line.
    pub lines: Vec<(f32, f32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Timeline {
    pub spans: Vec<ShotSpan>,
    pub total: f32,
}

/// One visible image layer, bottom to top.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub shot: usize,
    pub alpha: f32,
    pub framing: Framing,
}

/// Everything the story screen shows at one instant.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryFrame {
    pub layers: Vec<Layer>,
    /// Black overlay opacity.
    pub black: f32,
    /// `(shot, line, alpha)` of the visible subtitle line.
    pub subtitle: Option<(usize, usize, f32)>,
    /// Camera shake in screen pixels.
    pub shake: (f32, f32),
}

impl Timeline {
    pub fn build(shots: &[Shot]) -> Timeline {
        let mut spans = Vec::with_capacity(shots.len());
        let mut cursor = LEAD_IN_BLACK;
        for (i, shot) in shots.iter().enumerate() {
            let entry = entry_secs(shots, i);
            let reads: Vec<f32> = shot.lines.iter().map(|l| reading_secs(l.text)).collect();
            let gaps = LINE_GAP * reads.len().saturating_sub(1) as f32;
            let need = entry + reads.iter().sum::<f32>() + gaps + LINE_TAIL;
            let start = cursor;
            let end = start + shot.min_secs.max(need);
            let mut at = start + entry;
            let lines = reads
                .iter()
                .map(|r| {
                    let line = (at, at + r);
                    at += r + LINE_GAP;
                    line
                })
                .collect();
            cursor = match shot.exit {
                Exit::Crossfade => end - CROSSFADE,
                Exit::ThroughBlack => end + BLACK_HOLD,
                Exit::ToBlack => end,
            };
            spans.push(ShotSpan { start, end, lines });
        }
        let total = spans.last().map_or(0.0, |s| s.end);
        Timeline { spans, total }
    }

    pub fn sample(&self, shots: &[Shot], t: f32) -> StoryFrame {
        let mut frame = StoryFrame {
            layers: Vec::new(),
            black: 0.0,
            subtitle: None,
            shake: (0.0, 0.0),
        };
        if t < LEAD_IN_BLACK || t >= self.total {
            frame.black = 1.0;
            return frame;
        }
        for (i, (span, shot)) in self.spans.iter().zip(shots).enumerate() {
            frame.black = frame.black.max(match shot.exit {
                Exit::ThroughBlack if t >= span.end && t < span.end + BLACK_HOLD => 1.0,
                Exit::ThroughBlack if t < span.end => ramp(t, span.end - BLACK_OUT, BLACK_OUT),
                Exit::ToBlack if t < span.end => ramp(t, span.end - END_FADE, END_FADE),
                _ => 0.0,
            });
            if t < span.start || t >= span.end {
                continue;
            }
            let p = smoothstep((t - span.start) / (span.end - span.start));
            let mut framing = Framing {
                cx: lerp(shot.from.cx, shot.to.cx, p),
                cy: lerp(shot.from.cy, shot.to.cy, p),
                zoom: lerp(shot.from.zoom, shot.to.zoom, p),
            };
            let punch_from = span.end - PUNCH_SECS;
            if shot.punch_in && t >= punch_from {
                let q = ramp(t, punch_from, PUNCH_SECS);
                framing.zoom *= 1.0 + (PUNCH_ZOOM - 1.0) * q;
                let amp = SHAKE_PX * (1.0 - q);
                frame.shake = (amp * (t * 53.0).sin(), amp * (t * 47.0).cos());
            }
            frame.layers.push(Layer {
                shot: i,
                alpha: ramp(t, span.start, entry_secs(shots, i)),
                framing: clamp_framing(framing),
            });
            if frame.subtitle.is_none()
                && let Some(k) = span.lines.iter().position(|&(a, b)| t >= a && t < b)
            {
                let (a, b) = span.lines[k];
                let alpha = ((t - a) / LINE_FADE).min((b - t) / LINE_FADE).min(1.0);
                frame.subtitle = Some((i, k, alpha));
            }
        }
        frame
    }
}

/// Keep the framed view inside the image (zoom ≥ 1).
pub fn clamp_framing(f: Framing) -> Framing {
    let zoom = f.zoom.max(1.0);
    let half = 0.5 / zoom;
    Framing {
        cx: f.cx.clamp(half, 1.0 - half),
        cy: f.cy.clamp(half, 1.0 - half),
        zoom,
    }
}

/// Sprite size and centre offset (world units, view centred on the origin,
/// y up) that show `f` of an `image`-sized picture in a `view`-sized window,
/// always covering the whole view.
pub fn layer_rect(view: (f32, f32), image: (f32, f32), f: Framing) -> ((f32, f32), (f32, f32)) {
    let cover = (view.0 / image.0).max(view.1 / image.1) * f.zoom.max(1.0);
    let (w, h) = (image.0 * cover, image.1 * cover);
    let (sx, sy) = (((w - view.0) / 2.0).max(0.0), ((h - view.1) / 2.0).max(0.0));
    let ox = ((0.5 - f.cx) * w).clamp(-sx, sx);
    let oy = ((f.cy - 0.5) * h).clamp(-sy, sy);
    ((w, h), (ox, oy))
}

// --- Phases: story → (skip fade) → title card → game -----------------------

/// "Skip story" hint: visible this long after the first Space press.
pub const HINT_SECS: f32 = 4.0;
pub const HINT_FADE: f32 = 0.2;
/// Second Space: fade the story to black over this.
pub const SKIP_FADE: f32 = 0.5;
/// Title card: fade in, hold, fade out; can be shortened after `TITLE_MIN`.
pub const TITLE_IN: f32 = 0.6;
pub const TITLE_HOLD: f32 = 3.0;
pub const TITLE_OUT: f32 = 0.6;
pub const TITLE_MIN: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Story,
    SkipFade,
    TitleCard,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntroEvent {
    /// The story finished or was skipped: remember it as seen.
    StoryEnded,
    /// Title card done: start playing.
    EnterGame,
}

/// Whether the story cinematic plays this time.
pub fn story_should_play(seen: bool, force: bool, skip: bool) -> bool {
    !skip && (force || !seen)
}

/// Intro progress (a Bevy resource; the rules stay engine-free).
#[derive(bevy::prelude::Resource, Debug, Clone)]
pub struct IntroModel {
    pub phase: Phase,
    /// Seconds into the story timeline.
    pub story_t: f32,
    /// Seconds into the current phase.
    pub phase_t: f32,
    /// `story_t` when the skip hint was last shown.
    pub hint_shown_at: Option<f32>,
    /// Story black level when the skip began (the skip fade starts there).
    pub skip_from_black: f32,
}

impl IntroModel {
    pub fn new(play_story: bool) -> Self {
        Self {
            phase: if play_story {
                Phase::Story
            } else {
                Phase::TitleCard
            },
            story_t: 0.0,
            phase_t: 0.0,
            hint_shown_at: None,
            skip_from_black: 0.0,
        }
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_t = 0.0;
    }

    fn hint_visible(&self) -> bool {
        self.hint_shown_at
            .is_some_and(|at| self.story_t - at <= HINT_SECS)
    }

    /// Advance by `dt` real seconds; returns what happened.
    pub fn tick(&mut self, dt: f32, story_total: f32) -> Vec<IntroEvent> {
        let mut events = Vec::new();
        self.phase_t += dt;
        match self.phase {
            Phase::Story => {
                self.story_t += dt;
                if self.story_t >= story_total {
                    events.push(IntroEvent::StoryEnded);
                    self.enter(Phase::TitleCard);
                }
            }
            Phase::SkipFade => {
                if self.phase_t >= SKIP_FADE {
                    events.push(IntroEvent::StoryEnded);
                    self.enter(Phase::TitleCard);
                }
            }
            Phase::TitleCard => {
                if self.phase_t >= TITLE_IN + TITLE_HOLD + TITLE_OUT {
                    events.push(IntroEvent::EnterGame);
                    self.enter(Phase::Done);
                }
            }
            Phase::Done => {}
        }
        events
    }

    /// Space was newly pressed.
    pub fn press_space(&mut self) {
        match self.phase {
            Phase::Story if self.hint_visible() => self.enter(Phase::SkipFade),
            Phase::Story => self.hint_shown_at = Some(self.story_t),
            Phase::TitleCard => self.shorten_title(),
            Phase::SkipFade | Phase::Done => {}
        }
    }

    fn shorten_title(&mut self) {
        if self.phase_t >= TITLE_MIN {
            self.phase_t = self.phase_t.max(TITLE_IN + TITLE_HOLD);
        }
    }

    /// Enter was newly pressed.
    pub fn press_enter(&mut self) {
        if self.phase == Phase::TitleCard {
            self.shorten_title();
        }
    }

    pub fn hint_alpha(&self) -> f32 {
        match (self.phase, self.hint_shown_at) {
            (Phase::Story, Some(at)) if self.hint_visible() => {
                let age = self.story_t - at;
                (age / HINT_FADE)
                    .min((HINT_SECS - age) / HINT_FADE)
                    .clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    /// Black overlay during `SkipFade`, rising from the story's black level.
    pub fn skip_black(&self) -> f32 {
        match self.phase {
            Phase::Story => self.skip_from_black,
            Phase::SkipFade => {
                let k = (self.phase_t / SKIP_FADE).min(1.0);
                self.skip_from_black + (1.0 - self.skip_from_black) * k
            }
            Phase::TitleCard | Phase::Done => 1.0,
        }
    }

    pub fn title_alpha(&self) -> f32 {
        if self.phase != Phase::TitleCard {
            return 0.0;
        }
        let end = TITLE_IN + TITLE_HOLD + TITLE_OUT;
        (self.phase_t / TITLE_IN)
            .min((end - self.phase_t) / TITLE_OUT)
            .clamp(0.0, 1.0)
    }
}

/// [`layer_rect`] plus camera shake (screen pixels, y down).
pub fn place_layer(
    view: (f32, f32),
    image: (f32, f32),
    f: Framing,
    shake: (f32, f32),
) -> ((f32, f32), (f32, f32)) {
    let ((w, h), (ox, oy)) = layer_rect(view, image, f);
    // Clamp after shaking so the picture never uncovers the view edge.
    let (sx, sy) = (((w - view.0) / 2.0).max(0.0), ((h - view.1) / 2.0).max(0.0));
    (
        (w, h),
        ((ox + shake.0).clamp(-sx, sx), (oy - shake.1).clamp(-sy, sy)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intro::script::CHAPTER1;

    fn run(m: &mut IntroModel, secs: f32, total: f32) -> Vec<IntroEvent> {
        let dt = 1.0 / 60.0;
        let mut events = Vec::new();
        let mut t = 0.0;
        while t < secs - 1e-6 {
            events.extend(m.tick(dt, total));
            t += dt;
        }
        events
    }

    #[test]
    fn decide_story() {
        assert!(story_should_play(false, false, false));
        assert!(!story_should_play(true, false, false));
        assert!(story_should_play(true, true, false));
        assert!(!story_should_play(false, true, true));
    }

    #[test]
    fn first_space_shows_hint_second_skips() {
        let mut m = IntroModel::new(true);
        run(&mut m, 5.0, 80.0);
        m.press_space();
        assert_eq!(m.phase, Phase::Story);
        run(&mut m, 0.3, 80.0);
        assert_eq!(m.hint_alpha(), 1.0);
        m.press_space();
        assert_eq!(m.phase, Phase::SkipFade);
        let ev = run(&mut m, SKIP_FADE + 0.05, 80.0);
        assert_eq!(ev, vec![IntroEvent::StoryEnded]);
        assert_eq!(m.phase, Phase::TitleCard);
    }

    #[test]
    fn hint_expires() {
        let mut m = IntroModel::new(true);
        m.press_space();
        run(&mut m, HINT_SECS + 0.1, 80.0);
        assert_eq!(m.hint_alpha(), 0.0);
        m.press_space();
        assert_eq!(m.phase, Phase::Story);
        assert!(m.hint_alpha() < 1.0);
    }

    #[test]
    fn skip_on_hint_boundary() {
        let mut m = IntroModel::new(true);
        m.press_space();
        run(&mut m, HINT_SECS - 1.0 / 30.0, 80.0);
        m.press_space();
        assert_eq!(m.phase, Phase::SkipFade);
    }

    #[test]
    fn skip_fade_rises_from_story_black() {
        let mut m = IntroModel::new(true);
        m.press_space();
        m.skip_from_black = 0.4;
        m.press_space();
        assert!((m.skip_black() - 0.4).abs() < 1e-4);
        run(&mut m, SKIP_FADE / 2.0, 80.0);
        assert!(m.skip_black() > 0.6 && m.skip_black() < 0.8);
    }

    #[test]
    fn natural_end_then_title_then_game() {
        let mut m = IntroModel::new(true);
        let ev = run(&mut m, 10.1, 10.0);
        assert_eq!(ev, vec![IntroEvent::StoryEnded]);
        assert_eq!(m.phase, Phase::TitleCard);
        let ev = run(&mut m, TITLE_IN + TITLE_HOLD + TITLE_OUT + 0.1, 10.0);
        assert_eq!(ev, vec![IntroEvent::EnterGame]);
        assert_eq!(m.phase, Phase::Done);
        assert!(run(&mut m, 5.0, 10.0).is_empty());
    }

    #[test]
    fn no_story_goes_straight_to_title_without_story_event() {
        let mut m = IntroModel::new(false);
        assert_eq!(m.phase, Phase::TitleCard);
        assert_eq!(run(&mut m, 5.0, 80.0), vec![IntroEvent::EnterGame]);
    }

    #[test]
    fn title_alpha_fades_in_holds_and_out() {
        let mut m = IntroModel::new(false);
        assert_eq!(m.title_alpha(), 0.0);
        run(&mut m, TITLE_IN + 1.0, 0.0);
        assert_eq!(m.title_alpha(), 1.0);
        run(&mut m, TITLE_HOLD - 1.0 + TITLE_OUT / 2.0, 0.0);
        assert!(m.title_alpha() > 0.3 && m.title_alpha() < 0.7);
    }

    #[test]
    fn title_can_be_shortened_after_min() {
        let mut m = IntroModel::new(false);
        run(&mut m, 0.5, 0.0);
        m.press_enter();
        assert!(m.phase_t < 0.6);
        run(&mut m, 0.6, 0.0);
        m.press_space();
        assert!((m.phase_t - (TITLE_IN + TITLE_HOLD)).abs() < 1e-4);
        assert_eq!(
            run(&mut m, TITLE_OUT + 0.05, 0.0),
            vec![IntroEvent::EnterGame]
        );
    }

    #[test]
    fn enter_does_nothing_in_story() {
        let mut m = IntroModel::new(true);
        m.press_enter();
        assert_eq!(m.phase, Phase::Story);
        assert_eq!(m.hint_shown_at, None);
    }

    #[test]
    fn reading_time_rule() {
        assert_eq!(reading_secs("..."), READ_MIN);
        assert!((reading_secs(&"a".repeat(140)) - (140.0 / 17.0 + 0.4)).abs() < 1e-4);
        // Counts characters, not bytes.
        assert_eq!(
            reading_secs(&"ş".repeat(140)),
            reading_secs(&"a".repeat(140))
        );
    }

    #[test]
    fn spans_cover_story_and_stretch_for_text() {
        let tl = Timeline::build(CHAPTER1);
        assert_eq!(tl.spans.len(), 9);
        assert_eq!(tl.spans[0].start, LEAD_IN_BLACK);
        for (s, shot) in tl.spans.iter().zip(CHAPTER1) {
            assert!(s.end - s.start >= shot.min_secs - 1e-4);
            assert_eq!(s.lines.len(), shot.lines.len());
            for w in s.lines.windows(2) {
                assert!(w[1].0 >= w[0].1 + LINE_GAP - 1e-4);
            }
            assert!(s.lines.last().unwrap().1 <= s.end - LINE_TAIL + 1e-4);
        }
        assert!(tl.spans[7].end - tl.spans[7].start > 9.0);
        assert!((tl.spans[6].start - (tl.spans[5].end + BLACK_HOLD)).abs() < 1e-4);
        assert!((tl.spans[1].start - (tl.spans[0].end - CROSSFADE)).abs() < 1e-4);
        assert!(tl.total > 65.0 && tl.total < 90.0, "total {}", tl.total);
    }

    #[test]
    fn black_at_edges_and_through_black_cut() {
        let tl = Timeline::build(CHAPTER1);
        assert_eq!(tl.sample(CHAPTER1, 0.5).black, 1.0);
        assert_eq!(tl.sample(CHAPTER1, tl.total + 0.1).black, 1.0);
        let mid = tl.spans[5].end + BLACK_HOLD * 0.5;
        assert_eq!(tl.sample(CHAPTER1, mid).black, 1.0);
        let calm = (tl.spans[2].start + tl.spans[2].end) / 2.0;
        assert_eq!(tl.sample(CHAPTER1, calm).black, 0.0);
    }

    #[test]
    fn crossfade_has_two_layers_top_rising() {
        let tl = Timeline::build(CHAPTER1);
        let t = tl.spans[1].start + CROSSFADE / 2.0;
        let f = tl.sample(CHAPTER1, t);
        assert_eq!(
            f.layers.iter().map(|l| l.shot).collect::<Vec<_>>(),
            vec![0, 1]
        );
        assert_eq!(f.layers[0].alpha, 1.0);
        assert!(f.layers[1].alpha > 0.3 && f.layers[1].alpha < 0.7);
        let solo = tl.sample(CHAPTER1, tl.spans[3].start + CROSSFADE + 0.5);
        assert_eq!(solo.layers.len(), 1);
        assert_eq!(solo.layers[0].alpha, 1.0);
    }

    #[test]
    fn same_time_same_frame() {
        let tl = Timeline::build(CHAPTER1);
        assert_eq!(tl.sample(CHAPTER1, 23.456), tl.sample(CHAPTER1, 23.456));
    }

    #[test]
    fn framing_moves_from_start_to_end() {
        let tl = Timeline::build(CHAPTER1);
        let s = &tl.spans[2];
        let a = tl
            .sample(CHAPTER1, s.start + CROSSFADE + 0.01)
            .layers
            .last()
            .unwrap()
            .framing;
        let b = tl.sample(CHAPTER1, s.end - CROSSFADE - 0.01).layers[0].framing;
        assert!(a.cx < 0.45 && b.cx > 0.55, "{a:?} -> {b:?}");
    }

    #[test]
    fn shake_only_during_punch_in() {
        let tl = Timeline::build(CHAPTER1);
        assert_eq!(
            tl.sample(CHAPTER1, tl.spans[5].start + 1.0).shake,
            (0.0, 0.0)
        );
        let f = tl.sample(CHAPTER1, tl.spans[5].end - PUNCH_SECS * 0.8);
        assert!(f.shake.0.abs() + f.shake.1.abs() > 0.0);
        assert!(f.shake.0.abs() <= SHAKE_PX && f.shake.1.abs() <= SHAKE_PX);
    }

    #[test]
    fn subtitle_follows_lines() {
        let tl = Timeline::build(CHAPTER1);
        let (a, b) = tl.spans[1].lines[2];
        assert_eq!(
            tl.sample(CHAPTER1, (a + b) / 2.0).subtitle,
            Some((1, 2, 1.0))
        );
        assert_eq!(tl.sample(CHAPTER1, 0.5).subtitle, None);
        let edge = tl.sample(CHAPTER1, a + LINE_FADE / 2.0).subtitle.unwrap();
        assert!(edge.2 > 0.0 && edge.2 < 1.0);
    }

    #[test]
    fn clamp_keeps_view_inside_image() {
        let f = clamp_framing(Framing {
            cx: 0.0,
            cy: 1.0,
            zoom: 0.5,
        });
        assert_eq!(f.zoom, 1.0);
        assert_eq!((f.cx, f.cy), (0.5, 0.5));
        let g = clamp_framing(Framing {
            cx: 0.0,
            cy: 0.9,
            zoom: 2.0,
        });
        assert_eq!((g.cx, g.cy), (0.25, 0.75));
    }

    #[test]
    fn shake_never_uncovers_the_view() {
        let tl = Timeline::build(CHAPTER1);
        let span = &tl.spans[5];
        for view in [(1920.0, 1080.0), (1280.0, 1024.0), (3440.0, 1440.0)] {
            let mut t = span.end - PUNCH_SECS;
            while t < span.end {
                let f = tl.sample(CHAPTER1, t);
                for layer in &f.layers {
                    let ((w, h), (ox, oy)) =
                        place_layer(view, (1672.0, 941.0), layer.framing, f.shake);
                    let e = 1e-2;
                    assert!(ox - w / 2.0 <= -view.0 / 2.0 + e && ox + w / 2.0 >= view.0 / 2.0 - e);
                    assert!(
                        oy - h / 2.0 <= -view.1 / 2.0 + e && oy + h / 2.0 >= view.1 / 2.0 - e,
                        "t {t}"
                    );
                }
                t += 1.0 / 240.0;
            }
        }
    }

    #[test]
    fn layer_rect_covers_view_for_any_aspect() {
        let views = [
            (1920.0, 1080.0),
            (1280.0, 1024.0),
            (3440.0, 1440.0),
            (800.0, 1200.0),
        ];
        let framings = [
            Framing {
                cx: 0.5,
                cy: 0.5,
                zoom: 1.0,
            },
            Framing {
                cx: 0.0,
                cy: 0.0,
                zoom: 1.4,
            },
            Framing {
                cx: 1.0,
                cy: 1.0,
                zoom: 1.4,
            },
        ];
        for view in views {
            for f in framings {
                let ((w, h), (ox, oy)) = layer_rect(view, (1672.0, 941.0), clamp_framing(f));
                let e = 1e-2;
                assert!(ox - w / 2.0 <= -view.0 / 2.0 + e, "{view:?} {f:?}");
                assert!(ox + w / 2.0 >= view.0 / 2.0 - e, "{view:?} {f:?}");
                assert!(oy - h / 2.0 <= -view.1 / 2.0 + e, "{view:?} {f:?}");
                assert!(oy + h / 2.0 >= view.1 / 2.0 - e, "{view:?} {f:?}");
            }
        }
        // A centred frame stays centred; moving right shows the right side.
        let (_, (ox, _)) = layer_rect(
            (1920.0, 1080.0),
            (1672.0, 941.0),
            Framing {
                cx: 0.5,
                cy: 0.5,
                zoom: 1.2,
            },
        );
        assert!(ox.abs() < 1e-3);
        let (_, (ox, _)) = layer_rect(
            (1920.0, 1080.0),
            (1672.0, 941.0),
            Framing {
                cx: 0.6,
                cy: 0.5,
                zoom: 1.2,
            },
        );
        assert!(ox < 0.0);
    }
}
