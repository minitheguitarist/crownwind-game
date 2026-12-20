// Lines are rasterized with the same Turkish bitmap font as the cinematic.
pub struct Copy {
    pub prince: &'static str,
    pub opening: [&'static str; 4],
    pub steps: [(&'static str, &'static str); 3],
    pub next: &'static str,
    pub play: &'static str,
}

pub fn localized(locale: &str) -> Copy {
    if locale
        .split(['-', '_', '.'])
        .next()
        .is_some_and(|s| s.eq_ignore_ascii_case("en"))
    {
        Copy {
            prince: "Prince",
            opening: [
                "They went this way. I'm sure of it.",
                "First, I need to catch my breath and get my strength back.",
                "A weapon would help. And I could use someone at my side.",
                "Time to go. Hold on, Elena!",
            ],
            steps: [
                ("First steps", "Use A and D or the arrow keys to move."),
                ("Over the gap", "Tap Space to hop. Hold it to jump higher."),
                (
                    "Up the wall",
                    "Slide against the wall, then press Space to leap away.",
                ),
            ],
            next: "Enter   Next",
            play: "Enter   Try it",
        }
    } else {
        Copy {
            prince: "Prens",
            opening: [
                "Bu yoldan gittiler. Eminim.",
                "Peşlerine düşmeden önce soluklanıp eski gücüme kavuşmalıyım.",
                "Bir silah bulmalıyım. Bu yolda güvenebileceğim bir yoldaş da iyi olur.",
                "Hadi, yola koyulalım. Bekle beni, Elena!",
            ],
            steps: [
                ("İlk adımlar", "A ve D ile ya da yön tuşlarıyla yürü."),
                (
                    "Boşluğu aş",
                    "Kısa sıçramak için Boşluk tuşuna dokun. Daha yükseğe çıkmak için basılı tut.",
                ),
                (
                    "Duvardan sıçra",
                    "Duvara doğru ilerle. Aşağı kayarken Boşluk tuşuna bas ve karşı duvara sıçra.",
                ),
            ],
            next: "Enter   İleri",
            play: "Enter   Dene",
        }
    }
}
