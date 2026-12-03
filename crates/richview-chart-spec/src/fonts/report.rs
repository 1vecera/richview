//! Canonical report font catalogs and their accompanying notices.

pub const MANIFEST: &str = include_str!("../../assets/font-manifest.json");
pub const COVERAGE: &str = include_str!("../../assets/font-coverage.txt");
pub const MATH_CATALOG: &str = include_str!("../../assets/fonts-math.css");
pub const EDITORIAL_CATALOG: &str = include_str!("../../assets/fonts-editorial.css");
pub const SLEEK_CATALOG: &str = include_str!("../../assets/fonts-sleek.css");

pub const CATALOGS: &[(&str, &str)] = &[
    ("fonts-editorial.css", EDITORIAL_CATALOG),
    (
        "fonts-brutalist.css",
        include_str!("../../assets/fonts-brutalist.css"),
    ),
    (
        "fonts-scientific.css",
        include_str!("../../assets/fonts-scientific.css"),
    ),
    ("fonts-sleek.css", SLEEK_CATALOG),
    (
        "fonts-hand-drawn.css",
        include_str!("../../assets/fonts-hand-drawn.css"),
    ),
];

macro_rules! notice {
    ($name:literal, $file:literal) => {
        (
            $name,
            include_str!(concat!("../../assets/font-licenses/", $file, ".txt")),
        )
    };
}

pub const LICENSES: &[(&str, &str)] = &[
    notice!("Big Shoulders", "big-shoulders"),
    notice!("Geist", "geist"),
    notice!("Geist Mono", "geist-mono"),
    notice!("IBM Plex Mono", "ibm-plex-mono"),
    notice!("Newsreader", "newsreader"),
    notice!("Patrick Hand", "patrick-hand"),
    notice!("Source Code Pro", "source-code-pro"),
    notice!("Source Sans 3", "source-sans-3"),
    notice!("Source Serif 4", "source-serif-4"),
    notice!("Space Grotesk", "space-grotesk"),
    notice!("Space Mono", "space-mono"),
    notice!("STIX Two Math", "stix-two-math"),
];
