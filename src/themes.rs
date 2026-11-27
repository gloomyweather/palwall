use std::{collections::HashSet, fs, path::Path};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Theme {
    CatppuccinLatte,
    CatppuccinFrappe,
    CatppuccinMacchiato,
    CatppuccinMocha,
    Dracula,
    GruvboxDark,
    GruvboxLight,
    Nord,
}

impl Theme {
    pub fn name(self) -> String {
        self.to_possible_value()
            .expect("every theme has a name")
            .get_name()
            .to_owned()
    }

    pub fn colors(self) -> Vec<[u8; 3]> {
        let hex = match self {
            Self::CatppuccinLatte => {
                "
                dc8a78 dd7878 ea76cb 8839ef d20f39 e64553 fe640b df8e1d 40a02b 179299 04a5e5 209fb5
                1e66f5 7287fd 4c4f69 5c5f77 6c6f85 7c7f93 8c8fa1 9ca0b0 acb0be bcc0cc ccd0da
                eff1f5 e6e9ef dce0e8"
            }
            Self::CatppuccinFrappe => {
                "
                f2d5cf eebebe f4b8e4 ca9ee6 e78284 ea999c ef9f76 e5c890 a6d189 81c8be 99d1db 85c1dc
                8caaee babbf1 c6d0f5 b5bfe2 a5adce 949cbb 838ba7 737994 626880 51576d 414559
                303446 292c3c 232634"
            }
            Self::CatppuccinMacchiato => {
                "
                f4dbd6 f0c6c6 f5bde6 c6a0f6 ed8796 ee99a0 f5a97f eed49f a6da95 8bd5ca 91d7e3 7dc4e4
                8aadf4 b7bdf8 cad3f5 b8c0e0 a5adcb 939ab7 8087a2 6e738d 5b6078 494d64 363a4f
                24273a 1e2030 181926"
            }
            Self::CatppuccinMocha => {
                "
                f5e0dc f2cdcd f5c2e7 cba6f7 f38ba8 eba0ac fab387 f9e2af a6e3a1 94e2d5 89dceb 74c7ec
                89b4fa b4befe cdd6f4 bac2de a6adc8 9399b2 7f849c 6c7086 585b70 45475a 313244
                1e1e2e 181825 11111b"
            }
            Self::Dracula => {
                "
                282a36 f8f8f2 44475a 6272a4 ff5555 ffb86c f1fa8c 50fa7b bd93f9 8be9fd ff79c6"
            }
            Self::GruvboxDark => {
                "
                282828 3c3836 504945 665c54 7c6f64 928374 a89984 bdae93 d5c4a1 ebdbb2 fbf1c7
                fb4934 b8bb26 fabd2f 83a598 d3869b 8ec07c fe8019"
            }
            Self::GruvboxLight => {
                "
                fbf1c7 ebdbb2 d5c4a1 bdae93 a89984 928374 7c6f64 665c54 504945 3c3836 282828
                9d0006 79740e b57614 076678 8f3f71 427b58 af3a03"
            }
            Self::Nord => {
                "
                2e3440 3b4252 434c5e 4c566a d8dee9 e5e9f0 eceff4 8fbcbb 88c0d0 81a1c1 5e81ac
                bf616a d08770 ebcb8b a3be8c b48ead"
            }
        };
        parse_colors(hex.split_ascii_whitespace())
            .expect("built-in theme must contain valid colors")
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PaletteFile {
    colors: Vec<String>,
}

pub fn load_palette(path: &Path) -> Result<Vec<[u8; 3]>> {
    let load = || {
        let contents = fs::read_to_string(path)?;
        let palette: PaletteFile = toml::from_str(&contents)?;
        parse_colors(palette.colors.iter().map(String::as_str))
    };
    load().with_context(|| format!("could not load palette {}", path.display()))
}

pub fn parse_colors<'a>(values: impl IntoIterator<Item = &'a str>) -> Result<Vec<[u8; 3]>> {
    let mut colors = Vec::new();
    let mut seen = HashSet::new();

    for value in values {
        let hex = value.strip_prefix('#').unwrap_or(value);
        ensure!(
            hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "invalid color {value:?}: expected six hexadecimal digits, e.g. #cba6f7"
        );
        let [_, red, green, blue] = u32::from_str_radix(hex, 16)?.to_be_bytes();
        let color = [red, green, blue];
        if seen.insert(color) {
            colors.push(color);
        }
    }

    ensure!(
        colors.len() >= 2,
        "a palette needs at least two distinct colors"
    );
    Ok(colors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_palettes_have_expected_color_counts() {
        let counts: Vec<_> = Theme::value_variants()
            .iter()
            .map(|theme| theme.colors().len())
            .collect();
        assert_eq!(counts, [26, 26, 26, 26, 11, 18, 18, 16]);
    }

    #[test]
    fn custom_colors_are_validated_and_deduplicated() {
        assert_eq!(
            parse_colors(["#FFFFFF", "ffffff", "000000"]).unwrap(),
            [[255; 3], [0; 3]]
        );
        assert!(parse_colors(["ffffff", "#FFFFFF"]).is_err());
        assert!(parse_colors(["#fff", "#000000"]).is_err());
        assert!(parse_colors(["+12345", "#000000"]).is_err());
        assert!(parse_colors(["#écccc", "#000000"]).is_err());
    }
}
