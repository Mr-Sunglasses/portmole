//! The mole from `artwork/logo.png`: hat, magnifying glass and molehill.
//!
//! It climbs out of the ground at the start, fidgets while there is nothing to
//! do, and takes part when a process is killed.

use std::time::Duration;

use ratatui::{
    style::{Color, Stylize},
    text::{Line, Span, Text},
};

pub const WIDTH: u16 = 19;
pub const HEIGHT: u16 = 7;

const HAT: Color = Color::Indexed(130);
const FUR: Color = Color::Indexed(104);
const SKIN: Color = Color::Indexed(211);
const GLASS: Color = Color::Indexed(153);
const DIRT: Color = Color::Indexed(173);
const PLAIN: Color = Color::Reset;

const FRAME: Duration = Duration::from_millis(125);
/// Frames until the mole has climbed out, one row at a time.
const CLIMB: u128 = 8;
/// Frames after which the fidgeting repeats.
const IDLE_LOOP: u128 = 80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Idle,
    /// Digging while a process is asked to exit.
    Busy,
    /// Something was killed.
    Happy,
    /// Something went wrong.
    Upset,
}

/// Every part has a fixed width, so nothing shifts when it changes.
struct Pose {
    /// Rows that are still below ground.
    sunk: usize,
    /// 7 characters
    eyes: &'static str,
    /// 1 character
    whisker: &'static str,
    /// 1 character
    mouth: &'static str,
    /// 3 characters
    glass: &'static str,
    /// The ground with its paws: 5, 3, 3, 3 and 4 characters.
    ground: [&'static str; 5],
}

const LOOK_AHEAD: &str = " o   o ";
const LOOK_LEFT: &str = "o   o  ";
const LOOK_RIGHT: &str = "  o   o";
const BLINK: &str = " -   - ";

const STILL: Pose = Pose {
    sunk: 0,
    eyes: LOOK_AHEAD,
    whisker: "=",
    mouth: "v",
    glass: "   ",
    ground: ["~~^~~", "(\")", "~~~", "(\")", "~^~~"],
};

/// Draws the mole as it looks after `elapsed`, or without any movement if that
/// is `None`.
pub fn draw(mood: Mood, elapsed: Option<Duration>) -> Text<'static> {
    let mut pose = STILL;
    if let Some(elapsed) = elapsed {
        animate(&mut pose, mood, elapsed.as_nanos() / FRAME.as_nanos());
    }
    match mood {
        Mood::Idle | Mood::Busy => {}
        Mood::Happy => {
            pose.eyes = " ^   ^ ";
            pose.mouth = "u";
        }
        Mood::Upset => {
            pose.eyes = " >   < ";
            pose.mouth = "n";
        }
    }
    render(&pose)
}

/// How long the frame that is shown after `elapsed` stays the same.
pub fn until_next_frame(elapsed: Duration) -> Duration {
    let shown = elapsed.as_nanos() % FRAME.as_nanos();
    FRAME - Duration::from_nanos(shown as u64)
}

fn animate(pose: &mut Pose, mood: Mood, frame: u128) {
    if frame < CLIMB {
        pose.sunk = (HEIGHT as usize - 1).min((CLIMB - 1 - frame) as usize);
        return;
    }
    match mood {
        Mood::Busy => {
            pose.eyes = if (frame / 4).is_multiple_of(2) {
                LOOK_LEFT
            } else {
                LOOK_RIGHT
            };
            pose.ground = if (frame / 2).is_multiple_of(2) {
                ["~^~~'", "(\")", "~'~", "(_)", "~~^~"]
            } else {
                ["~~^~~", "(_)", "'~~", "(\")", "'~^~"]
            };
        }
        Mood::Idle => {
            let frame = (frame - CLIMB) % IDLE_LOOP;
            pose.eyes = match frame {
                16 | 56 | 58 => BLINK,
                26..36 => LOOK_LEFT,
                42..50 => LOOK_RIGHT,
                _ => LOOK_AHEAD,
            };
            // Something catches the light where the mole is looking.
            pose.glass = match frame {
                29 => "/  ",
                30 => " / ",
                31 => "  /",
                _ => "   ",
            };
            // Sniffing
            if matches!(frame, 6 | 8 | 10 | 66 | 68 | 70) {
                pose.whisker = "~";
            }
        }
        Mood::Happy | Mood::Upset => {}
    }
}

fn render(pose: &Pose) -> Text<'static> {
    let [dirt_left, paw_left, dirt_middle, paw_right, dirt_right] = pose.ground;
    let body: [&[(&str, Color)]; HEIGHT as usize - 1] = [
        &[("        _____", HAT)],
        &[("     __|_____|__", HAT)],
        &[("    '-._______.-'", HAT)],
        &[
            (" .-.", GLASS),
            ("  /", FUR),
            (pose.eyes, PLAIN),
            ("\\", FUR),
        ],
        &[
            ("(", GLASS),
            (pose.glass, PLAIN),
            (")", GLASS),
            (pose.whisker, PLAIN),
            ("(  ", FUR),
            ("(_)", SKIN),
            ("  )", FUR),
            (pose.whisker, PLAIN),
        ],
        &[
            (" '-'", GLASS),
            ("\\", HAT),
            ("  \\  ", FUR),
            (pose.mouth, SKIN),
            ("  /", FUR),
        ],
    ];
    let ground: &[(&str, Color)] = if pose.sunk > 0 {
        &[("~~^~~~~~~~~~~~~^~~~", DIRT)]
    } else {
        &[
            (dirt_left, DIRT),
            ("\\", HAT),
            (paw_left, SKIN),
            (dirt_middle, DIRT),
            (paw_right, SKIN),
            (dirt_right, DIRT),
        ]
    };

    let line = |parts: &[(&'static str, Color)]| {
        Line::from_iter(
            parts
                .iter()
                .map(|&(text, color)| Span::from(text).fg(color)),
        )
    };
    let mut text = Text::from(vec![Line::default(); pose.sunk]);
    text.extend(
        body.iter()
            .take(body.len() - pose.sunk)
            .map(|row| line(row)),
    );
    text.push_line(line(ground));
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOODS: [Mood; 4] = [Mood::Idle, Mood::Busy, Mood::Happy, Mood::Upset];

    fn at(mood: Mood, frame: u128) -> Text<'static> {
        draw(mood, Some(FRAME * frame as u32))
    }

    #[test]
    fn nothing_shifts_between_frames() {
        let widths = |text: &Text| text.lines.iter().map(Line::width).collect::<Vec<_>>();
        let still = widths(&draw(Mood::Idle, None));
        assert_eq!(still.len(), HEIGHT as usize);
        assert_eq!(still.iter().max(), Some(&(WIDTH as usize)));
        for mood in MOODS {
            for frame in CLIMB..CLIMB + IDLE_LOOP {
                assert_eq!(widths(&at(mood, frame)), still, "{mood:?} {frame}");
            }
        }
    }

    #[test]
    fn climbs_out_of_the_ground() {
        let mut above_ground = Vec::new();
        for frame in 0..=CLIMB {
            let text = at(Mood::Idle, frame);
            assert_eq!(text.height(), HEIGHT as usize);
            above_ground.push(text.lines.iter().filter(|line| line.width() > 0).count());
        }
        assert_eq!(above_ground, [1, 1, 2, 3, 4, 5, 6, 7, 7]);
    }

    #[test]
    fn moves_only_when_animated() {
        let first = at(Mood::Idle, CLIMB);
        assert!((CLIMB..CLIMB + IDLE_LOOP).any(|frame| at(Mood::Idle, frame) != first));
        assert_eq!(draw(Mood::Idle, None), first);
        // The mood is information, so it shows either way.
        assert_ne!(draw(Mood::Happy, None), first);
        assert_ne!(draw(Mood::Upset, None), first);
    }

    #[test]
    fn frames_end_on_time() {
        assert_eq!(until_next_frame(Duration::ZERO), FRAME);
        assert_eq!(until_next_frame(FRAME), FRAME);
        assert_eq!(until_next_frame(FRAME * 3 / 2), FRAME / 2);
    }
}
