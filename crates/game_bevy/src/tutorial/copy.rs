// Lines are rasterized with the same Turkish bitmap font as the cinematic.
pub struct Copy {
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
