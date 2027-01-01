//! The terminal's own text and background colours, which it's asked for as
//! Zilch starts (OSC 10 and 11; most answer), and from them the greys of mode
//! lines and menus: shades between the two, so they stand out from the
//! background, and what's on them can be read, whatever the theme. Also the
//! theme's grey (its "bright black", OSC 4), for line numbers and comments,
//! which some themes have nearly the same as their background. Without
//! an answer they're fixed greys, which suit a black background.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// Asks for them, the grey first, as not all that tell the others tell it.
/// The answers come before that to a question asked after it
/// that every terminal answers.
pub const QUESTION: &str = "\x1b]4;8;?\x1b\\\x1b]10;?\x1b\\\x1b]11;?\x1b\\";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);

const WHITE: Rgb = Rgb(255, 255, 255);
const BLACK: Rgb = Rgb(0, 0, 0);

/// What's written on a shade, and the shade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    pub text: Rgb,
    pub back: Rgb,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shades {
    pub bar: Pair,
    pub other_bar: Pair,
    pub button: Pair,
    pub other_button: Pair,
    /// Buttons with nothing to do, on their bars.
    pub button_off: Pair,
    pub other_button_off: Pair,
    pub menu: Pair,
    /// Where searches look (`Style::SearchScope`): between the menu's and
    /// the other windows' mode lines.
    pub scope: Pair,
    /// Line numbers, comments and markup, on the background.
    pub quiet: Rgb,
    /// New: behind what a diff shows added, and taken out: the background
    /// a little green, or red; and of the 256 colours. And yellow, for its
    /// change marks where a run of changes does both.
    pub added: Rgb,
    pub removed: Rgb,
    pub changed: Rgb,
    pub added_256: u8,
    pub removed_256: u8,
    pub changed_256: u8,
}

impl Rgb {
    /// How bright it looks, from 0 to 1 (WCAG's relative luminance).
    fn luminance(self) -> f64 {
        let part = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(self.0) + 0.7152 * part(self.1) + 0.0722 * part(self.2)
    }

    /// How much the two stand out from each other: 1 for not at all, 21 for
    /// black and white. Text is easy to read from about 4.5.
    pub fn contrast(self, other: Rgb) -> f64 {
        let (a, b) = (self.luminance() + 0.05, other.luminance() + 0.05);
        (a / b).max(b / a)
    }

    /// Part of the way from this to `to`.
    fn towards(self, to: Rgb, part: f64) -> Rgb {
        let mix =
            |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * part).round() as u8;
        Rgb(mix(self.0, to.0), mix(self.1, to.1), mix(self.2, to.2))
    }

    /// The first on the way to each of `to` in turn that stands out from
    /// `from` by `contrast`, or the last there is.
    fn until(self, to: &[Rgb], from: Rgb, contrast: f64) -> Rgb {
        let mut at = self;
        for &to in to {
            let start = at;
            for step in 0..=50 {
                at = start.towards(to, f64::from(step) / 50.0);
                if at.contrast(from) >= contrast {
                    return at;
                }
            }
        }
        at
    }

    /// The nearest of the 6 by 6 by 6 cube's colours, not the greys.
    fn nearest_in_cube(self) -> u8 {
        let cube = [0, 95, 135, 175, 215, 255];
        let near = |c: u8| (0..6).min_by_key(|&i| c.abs_diff(cube[i])).unwrap_or(0) as u8;
        16 + 36 * near(self.0) + 6 * near(self.1) + near(self.2)
    }

    /// A tint of this background `twentieths` of the way towards `to`, and
    /// the same of the 256 colours: the nearest of the cube's, keeping its
    /// hue, as the nearest of all is a grey for a faint one (a quarter to
    /// green, on black, is grey 233), further on until it isn't the
    /// background's.
    fn tint_at(self, to: Rgb, twentieths: u8) -> (Rgb, u8) {
        let own = [self.nearest(), self.nearest_in_cube()];
        let of_256 = (twentieths..=20)
            .map(|i| self.towards(to, f64::from(i) / 20.0).nearest_in_cube())
            .find(|i| !own.contains(i))
            .unwrap_or_else(|| to.nearest_in_cube());
        (self.towards(to, f64::from(twentieths) / 20.0), of_256)
    }

    /// The nearest of the 256 colours: the 6 by 6 by 6 cube and the greys.
    pub fn nearest(self) -> u8 {
        let cube = [0, 95, 135, 175, 215, 255];
        let near = |c: u8| (0..6).min_by_key(|&i| c.abs_diff(cube[i])).unwrap_or(0);
        let (r, g, b) = (near(self.0), near(self.1), near(self.2));
        let colours = (16 + 36 * r + 6 * g + b, Rgb(cube[r], cube[g], cube[b]));
        let greys = (0..24).map(|i| {
            let c = 8 + 10 * i as u8;
            (232 + i, Rgb(c, c, c))
        });
        let far = |c: Rgb| {
            let d = |a: u8, b: u8| u32::from(a.abs_diff(b)).pow(2);
            d(c.0, self.0) + d(c.1, self.1) + d(c.2, self.2)
        };
        greys
            .chain([colours])
            .min_by_key(|&(_, c)| far(c))
            .map_or(16, |(i, _)| i as u8)
    }
}

impl Shades {
    /// For a terminal with this text and background, and this grey if it has
    /// said.
    pub fn of(text: Rgb, back: Rgb, grey: Option<Rgb>) -> Shades {
        // What's as far from the background as can be, for a theme whose own
        // text isn't far enough.
        let far = if back.contrast(WHITE) > back.contrast(BLACK) {
            WHITE
        } else {
            BLACK
        };
        let shade = |contrast: f64| {
            let back = back.until(&[text, far], back, contrast);
            let text = text.until(&[far], back, 4.5);
            Pair { text, back }
        };
        // The contrasts of the fixed greys, on black, or nearly; less on a
        // background in the middle, so text on them can still be read.
        let most = far.contrast(back);
        let stands_out = 2.8f64.min(most / 4.6).max(1.5);
        let other_stands_out = 1.0 + (stands_out - 1.0) / 3.0;
        // The current window's a little further, to stand out from them,
        // where its text can still be read on it.
        let bar_stands_out = 3.4f64.min(most / 4.6).max(stands_out);
        let (bar, other_bar) = (shade(bar_stands_out), shade(other_stands_out));
        let off = |on: Pair| Pair {
            text: on.back.towards(on.text, 0.45),
            back: on.back,
        };
        // The theme's grey, stronger if need be, but quieter than the text;
        // one that isn't (some light themes') is no use.
        let reads = text.contrast(back) * 0.8;
        let quiet = grey
            .filter(|g| g.contrast(back) <= reads)
            .unwrap_or(back)
            .until(&[text], back, reads.min(4.0));
        // Eight twentieths, and seven for red, which is the stronger: a
        // quarter was too dark in every colour (the user's, 2027-01-01).
        let (added, added_256) = back.tint_at(Rgb(0, 170, 0), 8);
        let (removed, removed_256) = back.tint_at(Rgb(220, 0, 0), 7);
        // Yellow, for change marks, half way: a quarter is a dull olive on
        // a dark background, which looks grey (the user's, 2026-12-29).
        let (changed, changed_256) = back.tint_at(Rgb(240, 200, 0), 10);
        Shades {
            bar,
            other_bar,
            button: shade(bar_stands_out * 1.4),
            other_button: shade(other_stands_out * 1.3),
            button_off: off(bar),
            other_button_off: off(other_bar),
            menu: shade(1.0 + (stands_out - 1.0) / 5.0),
            // Brighter than the other windows' mode lines, to be seen (the
            // user's, 2026-12-31; was 4/15, below them).
            scope: shade(1.0 + (stands_out - 1.0) * 7.0 / 15.0),
            quiet,
            added,
            removed,
            changed,
            added_256,
            removed_256,
            changed_256,
        }
    }
}

struct Told {
    text: Option<Rgb>,
    back: Option<Rgb>,
    grey: Option<Rgb>,
    shades: Option<Shades>,
}

static TOLD: Mutex<Told> = Mutex::new(Told {
    text: None,
    back: None,
    grey: None,
    shades: None,
});

/// Whether the terminal has been asked, and not yet answered both.
static ASKED: AtomicBool = AtomicBool::new(false);
/// Whether the shades have changed since what's on the screen was drawn.
static CHANGED: AtomicBool = AtomicBool::new(false);

pub fn asked() {
    ASKED.store(true, Ordering::Relaxed);
}

pub fn waiting() -> bool {
    ASKED.load(Ordering::Relaxed)
}

/// The shades to use, if the terminal has said what its colours are.
pub fn shades() -> Option<Shades> {
    TOLD.lock().ok()?.shades
}

pub fn changed() -> bool {
    CHANGED.swap(false, Ordering::Relaxed)
}

/// The terminal's answer, between `Esc ]` and its end: which colour, and
/// what it is.
pub fn answer(said: &str) {
    let Some((which, colour)) = said.rsplit_once(';') else {
        return;
    };
    let (Some(colour), Ok(mut told)) = (parse(colour), TOLD.lock()) else {
        return;
    };
    match which {
        "10" => told.text = Some(colour),
        "11" => told.back = Some(colour),
        "4;8" => told.grey = Some(colour),
        _ => return,
    }
    if let (Some(text), Some(back)) = (told.text, told.back) {
        told.shades = Some(Shades::of(text, back, told.grey));
        ASKED.store(false, Ordering::Relaxed);
        CHANGED.store(true, Ordering::Relaxed);
    }
}

/// `rgb:RRRR/GGGG/BBBB`, or with fewer digits, perhaps with more after it
/// (`rgba:`).
fn parse(colour: &str) -> Option<Rgb> {
    let (_, parts) = colour
        .split_once(':')
        .filter(|(k, _)| k.starts_with("rgb"))?;
    let mut parts = parts.split('/').map(|p| {
        let most = 16u32
            .checked_pow(p.len().try_into().ok()?)?
            .checked_sub(1)?;
        let c = u32::from_str_radix(p, 16).ok()?;
        (c * 255 + most / 2).checked_div(most).map(|c| c as u8)
    });
    Some(Rgb(parts.next()??, parts.next()??, parts.next()??))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(hex: u32) -> Rgb {
        Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
    }

    /// A diff's tints of the 256 colours keep their hue, and aren't the
    /// background's, on dark and light themes.
    #[test]
    fn tints_of_256_colours_show() {
        // Its red, green and blue, each from 0 to 5.
        let cube = |i: u8| ((i - 16) / 36, (i - 16) / 6 % 6, (i - 16) % 6);
        for back in [0x000000, 0x1e1e1e, 0x282a36, 0x002b36, 0xffffff, 0xfdf6e3] {
            let s = Shades::of(rgb(0xd0d0d0), rgb(back), None);
            for (i, red) in [(s.added_256, false), (s.removed_256, true)] {
                assert!((16..232).contains(&i), "{back:06x}: {i} is a grey");
                assert_ne!(i, rgb(back).nearest(), "{back:06x}");
                let (r, g, _) = cube(i);
                assert!(if red { r > g } else { g > r }, "{back:06x}: {i}");
            }
            // Yellow: red and green over blue.
            let i = s.changed_256;
            assert!((16..232).contains(&i), "{back:06x}: {i} is a grey");
            assert_ne!(i, rgb(back).nearest(), "{back:06x}");
            let (r, g, b) = cube(i);
            assert!(r > b && g > b, "{back:06x}: {i}");
        }
        // On black, a quarter to green would be grey 233: the cube's green.
        assert_eq!(Shades::of(rgb(0xffffff), rgb(0), None).added_256, 22);
    }

    #[test]
    fn answers_are_read() {
        assert_eq!(parse("rgb:2828/2a2a/3636"), Some(rgb(0x282a36)));
        assert_eq!(parse("rgb:ff/00/80"), Some(rgb(0xff0080)));
        assert_eq!(parse("rgb:f/0/8"), Some(rgb(0xff0088)));
        assert_eq!(parse("rgba:ffff/0000/8080/ffff"), Some(rgb(0xff0080)));
        for bad in ["", "?", "rgb:", "rgb:1/2", "rgb:x/y/z", "rgb:123456789/0/0"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    /// Names can be read and bars seen, the current one more than the
    /// others, in any theme, with all colours or the nearest of 256.
    #[test]
    fn bars_show_in_any_theme() {
        for (name, back, text) in [
            ("black", 0x000000, 0xffffff),
            ("xterm", 0x000000, 0xe5e5e5),
            ("Solarized Dark", 0x002b36, 0x839496),
            ("Solarized Light", 0xfdf6e3, 0x657b83),
            ("Nord", 0x2e3440, 0xd8dee9),
            ("Dracula", 0x282a36, 0xf8f8f2),
            ("Gruvbox Dark", 0x282828, 0xebdbb2),
            ("One Dark", 0x282c34, 0xabb2bf),
            ("GitHub Light", 0xffffff, 0x24292f),
            ("Zenburn", 0x3f3f3f, 0xdcdccc),
            ("white", 0xffffff, 0x000000),
            ("grey on grey", 0x808080, 0x909090),
        ] {
            let back = rgb(back);
            let s = Shades::of(rgb(text), back, None);
            let close = |p: Pair, shows: f64, reads: f64| {
                assert!(p.back.contrast(back) >= shows, "{name}: {p:?}");
                assert!(p.text.contrast(p.back) >= reads, "{name}: {p:?}");
            };
            // Nothing is far from a background in the middle.
            let (shows, reads) = match name {
                "grey on grey" => (1.4, 3.2),
                _ => (2.2, 4.4),
            };
            close(s.bar, shows, reads);
            close(s.other_bar, 1.0 + (shows - 1.0) / 3.0, reads);
            close(s.button, shows * 1.3, reads / 1.5);
            close(s.menu, 1.0 + (shows - 1.0) / 5.0, reads);
            assert!(
                s.bar.back.contrast(back) > 1.2 * s.other_bar.back.contrast(back),
                "{name}"
            );
        }
    }

    /// Line numbers and comments: the theme's grey where it can be read and
    /// is quieter than the text.
    #[test]
    fn line_numbers_show_in_any_theme() {
        for (name, back, text, grey, kept) in [
            ("Cobalt2", 0x132738, 0xffffff, 0x555555, false),
            ("Dracula", 0x282a36, 0xf8f8f2, 0x6272a4, false),
            ("Solarized Dark", 0x002b36, 0x839496, 0x002b36, false),
            ("Solarized Light", 0xfdf6e3, 0x657b83, 0x002b36, false),
            ("black", 0x000000, 0xffffff, 0x808080, true),
        ] {
            let (back, text, grey) = (rgb(back), rgb(text), rgb(grey));
            for told in [Some(grey), None] {
                let quiet = Shades::of(text, back, told).quiet;
                let shows = quiet.contrast(back);
                assert!(shows >= 3.2, "{name}: {shows} {quiet:?}");
                assert!(shows < 0.9 * text.contrast(back), "{name}: {shows}");
                if told.is_some() {
                    assert_eq!(quiet == grey, kept, "{name}: {quiet:?}");
                }
            }
        }
    }

    #[test]
    fn nearest_of_the_256() {
        assert_eq!(rgb(0x000000).nearest(), 16);
        assert_eq!(rgb(0xffffff).nearest(), 231);
        assert_eq!(rgb(0x585858).nearest(), 240);
        assert_eq!(rgb(0x303030).nearest(), 236);
        assert_eq!(rgb(0x5f87af).nearest(), 67);
    }
}
