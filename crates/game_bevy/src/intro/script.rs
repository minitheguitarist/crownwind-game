//! Chapter I story script: nine shots, camera framings and subtitle lines.
//! Text is the approved script verbatim; nothing here may reveal the
//! story's mysteries.

/// Who says a line (`Narrator` lines have no name).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Narrator,
    Kael,
    Elara,
    Guard,
    Commander,
}

impl Speaker {
    pub fn name(self) -> Option<&'static str> {
        match self {
            Speaker::Narrator => None,
            Speaker::Kael => Some("Kael"),
            Speaker::Elara => Some("Elara"),
            Speaker::Guard => Some("Muhafız"),
            Speaker::Commander => Some("Komutan"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub speaker: Speaker,
    pub text: &'static str,
}

/// Camera framing in image space: centre in 0–1, zoom ≥ 1 (1 = whole image).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Framing {
    pub cx: f32,
    pub cy: f32,
    pub zoom: f32,
}

/// How a shot hands over to the next one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Crossfade,
    ThroughBlack,
    ToBlack,
}

#[derive(Debug, Clone, Copy)]
pub struct Shot {
    pub title: &'static str,
    /// Asset path (PNG), relative to the asset root.
    pub image: &'static str,
    /// Planned length; stretched when the subtitles need more reading time.
    pub min_secs: f32,
    pub from: Framing,
    pub to: Framing,
    pub exit: Exit,
    /// Fast push-in with a short shake at the end of the shot.
    pub punch_in: bool,
    pub lines: &'static [Line],
}

const fn f(cx: f32, cy: f32, zoom: f32) -> Framing {
    Framing { cx, cy, zoom }
}

const fn l(speaker: Speaker, text: &'static str) -> Line {
    Line { speaker, text }
}

use Speaker::{Commander, Elara, Guard, Kael, Narrator};

// Framings are tuned on the real artwork (subject positions read off a 0.1
// grid). Centres closer to an edge than 0.5/zoom are clamped.
pub const CHAPTER1: &[Shot] = &[
    Shot {
        // Camera: from the cabin, slowly in towards the couple.
        title: "Her şeyden uzakta",
        image: "cinematics/chapter1/shot01.png",
        min_secs: 7.0,
        from: f(0.70, 0.40, 1.40),
        to: f(0.30, 0.35, 1.70),
        exit: Exit::Crossfade,
        punch_in: false,
        lines: &[
            l(
                Narrator,
                "Dünyanın unuttuğu bir ormanda, iki insan kendilerine küçük bir dünya kurmuştu.",
            ),
            l(
                Narrator,
                "Kael ve Elara'nın sahip olduğu pek az şey vardı. Ama birbirlerine sahiptiler.",
            ),
        ],
    },
    Shot {
        // Camera: from the kitchen table up to their smiling faces.
        title: "Küçük mutluluklar",
        image: "cinematics/chapter1/shot02.png",
        min_secs: 8.0,
        from: f(0.50, 0.70, 1.35),
        to: f(0.45, 0.30, 1.45),
        exit: Exit::Crossfade,
        punch_in: false,
        lines: &[
            l(Elara, "Kael, elmaları biraz daha küçük doğraman gerekiyor."),
            l(Kael, "Bu bir yemek hazırlığı mı, yoksa yetenek sınavı mı?"),
            l(Elara, "İkisi de. Ve şu an pek iyi gitmiyorsun."),
        ],
    },
    Shot {
        // Camera: gentle sideways move between the two.
        title: "Sıradan bir gün",
        image: "cinematics/chapter1/shot03.png",
        min_secs: 7.0,
        from: f(0.30, 0.40, 1.35),
        to: f(0.62, 0.40, 1.35),
        exit: Exit::Crossfade,
        punch_in: false,
        lines: &[
            l(
                Elara,
                "Bu gece hava soğuyacak gibi. Biraz daha odun getirebilir misin?",
            ),
            l(Kael, "Elbette. Döndüğümde yemeğimiz hazır olur mu?"),
            l(Elara, "Belki... Yeterince hızlı dönersen."),
        ],
    },
    Shot {
        // Camera: away from Kael, settling on Elara at the door.
        title: "Son vedalaşma",
        image: "cinematics/chapter1/shot04.png",
        min_secs: 6.0,
        from: f(0.68, 0.42, 1.40),
        to: f(0.30, 0.40, 1.60),
        exit: Exit::Crossfade,
        punch_in: false,
        lines: &[
            l(Elara, "Çok uzaklaşma, olur mu?"),
            l(Kael, "Merak etme. Hava kararmadan yanında olurum."),
        ],
    },
    Shot {
        // Camera: from the cabin across to the hidden guards.
        title: "Ormandaki gölgeler",
        image: "cinematics/chapter1/shot05.png",
        min_secs: 6.0,
        from: f(0.72, 0.42, 1.40),
        to: f(0.32, 0.50, 1.35),
        exit: Exit::Crossfade,
        punch_in: false,
        lines: &[
            l(Guard, "Komutanım... Sonunda onları bulduk."),
            l(
                Commander,
                "Adam uzaklaşana kadar bekleyin. Kralın emrini unutmayın.",
            ),
        ],
    },
    Shot {
        // Camera: fast push-in on Elara's face, slight shake, cut to black.
        title: "Paramparça olan huzur",
        image: "cinematics/chapter1/shot06.png",
        min_secs: 7.0,
        from: f(0.55, 0.50, 1.08),
        to: f(0.60, 0.30, 1.45),
        exit: Exit::ThroughBlack,
        punch_in: true,
        lines: &[
            l(Commander, "Bizimle geliyorsunuz. Kralın kesin emri."),
            l(Elara, "Hayır! Bırakın beni! Ben hiçbir yere gitmiyorum!"),
            l(Elara, "KAEL!"),
        ],
    },
    Shot {
        // Camera: from Kael's face to the open door and the broken things.
        title: "Sessizliğe dönüş",
        image: "cinematics/chapter1/shot07.png",
        min_secs: 7.0,
        from: f(0.30, 0.35, 1.45),
        to: f(0.62, 0.55, 1.35),
        exit: Exit::Crossfade,
        punch_in: false,
        lines: &[
            l(Kael, "Elara? Döndüm!"),
            l(Narrator, "..."),
            l(Kael, "Elara...?"),
            l(Kael, "ELARA!"),
        ],
    },
    Shot {
        // Camera: slowly from the flower in his hand up to his eyes.
        title: "Bir söz",
        image: "cinematics/chapter1/shot08.png",
        min_secs: 9.0,
        from: f(0.52, 0.48, 1.30),
        to: f(0.46, 0.30, 1.70),
        exit: Exit::Crossfade,
        punch_in: false,
        lines: &[
            l(Narrator, "Geçmişinden kaçabileceğini düşünmüştü."),
            l(
                Narrator,
                "Bir zamanlar kaybettiği her şeyi geride bırakmıştı. Şimdi ise geriye kalan tek şey de ondan alınmıştı.",
            ),
            l(Kael, "Bu kez seni kaybetmeyeceğim."),
        ],
    },
    Shot {
        // Camera: slowly out from Kael into the forest, then black.
        title: "Yolculuğun başlangıcı",
        image: "cinematics/chapter1/shot09.png",
        min_secs: 8.0,
        from: f(0.42, 0.35, 1.50),
        to: f(0.58, 0.45, 1.05),
        exit: Exit::ToBlack,
        punch_in: false,
        lines: &[
            l(Narrator, "O gün Kael, ardında yalnızca bir ev bırakmadı."),
            l(
                Narrator,
                "Bir daha geri dönemeyeceği bir hayatı geride bıraktı.",
            ),
            l(Kael, "Dayan Elara. Geliyorum."),
        ],
    },
];

pub const TITLE_CARD: [&str; 5] = [
    "C R O W N W I N D",
    "CHAPTER I",
    "Rüzgârın Götürdüğü",
    "Windwood Forest",
    "Oynanış başlıyor...",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::font_data::{SANS_SMALL, SERIF};

    #[test]
    fn nine_shots_in_story_order() {
        assert_eq!(CHAPTER1.len(), 9);
        assert_eq!(CHAPTER1[0].title, "Her şeyden uzakta");
        assert_eq!(CHAPTER1[8].title, "Yolculuğun başlangıcı");
        let total: f32 = CHAPTER1.iter().map(|s| s.min_secs).sum();
        assert_eq!(total, 65.0);
        for (i, s) in CHAPTER1.iter().enumerate() {
            assert_eq!(s.image, format!("cinematics/chapter1/shot{:02}.png", i + 1));
        }
        assert_eq!(CHAPTER1[5].exit, Exit::ThroughBlack);
        assert!(CHAPTER1[5].punch_in);
        assert_eq!(CHAPTER1[8].exit, Exit::ToBlack);
        assert_eq!(CHAPTER1.iter().map(|s| s.lines.len()).sum::<usize>(), 25);
        assert_eq!(Speaker::Guard.name(), Some("Muhafız"));
        assert_eq!(Speaker::Narrator.name(), None);
    }

    #[test]
    fn every_character_is_renderable() {
        for s in CHAPTER1 {
            for l in s.lines {
                let name = l.speaker.name().unwrap_or("");
                for ch in l.text.chars().chain(name.chars()).filter(|c| *c != ' ') {
                    assert!(SANS_SMALL.glyph(ch).is_some(), "{ch:?} in {:?}", l.text);
                }
            }
        }
        for t in TITLE_CARD {
            for ch in t.chars().filter(|c| *c != ' ') {
                assert!(
                    SERIF.glyph(ch).is_some() && SANS_SMALL.glyph(ch).is_some(),
                    "{ch:?}"
                );
            }
        }
    }

    #[test]
    fn every_line_fits_two_rows() {
        for s in CHAPTER1 {
            for l in s.lines {
                let name = l
                    .speaker
                    .name()
                    .map(|n| SANS_SMALL.measure(&format!("{n}:")) + 4)
                    .unwrap_or(0);
                let rows = SANS_SMALL.wrap(
                    l.text,
                    crate::intro::ui::SUBTITLE_W - name,
                    crate::intro::ui::SUBTITLE_W,
                );
                assert!(rows.len() <= 2, "{}", l.text);
            }
        }
    }

    #[test]
    fn framings_are_sane() {
        for s in CHAPTER1 {
            for f in [s.from, s.to] {
                assert!(f.zoom >= 1.0);
                assert!((0.0..=1.0).contains(&f.cx) && (0.0..=1.0).contains(&f.cy));
            }
        }
    }
}
