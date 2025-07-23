pub fn color_support() -> bool{
    crate::env::var("TERM")
                .unwrap_or_default()
                .trim()
        .starts_with("xterm")
}

pub fn truecolor_support() -> bool {
    crate::env::var("COLORTERM")
            .unwrap_or_default()
            .trim()
            .to_lowercase() == "truecolor"
}

pub fn color256_support() -> bool {
    color_support() && truecolor_support()
}
