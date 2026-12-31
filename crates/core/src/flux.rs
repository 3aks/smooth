//! The colours of f.lux. It keeps three of them, for the day, the evening and the night, and its shortcut moves the one in use.

/// Those there is a name for, in kelvin.
pub const COLOURS: [u16; 7] = [6500, 5000, 4200, 3400, 2300, 1900, 1200];
/// How close a colour has to be to count as one of those: the shortcut moves by 250 K.
const NEAR: u16 = 125;

/// Whether the shortcut has to be pressed once more to get from one colour to another, and then whether it is the one that goes up.
pub fn step(now: u16, want: u16) -> Option<bool> {
    (now.abs_diff(want) > NEAR).then_some(want > now)
}
/// Whether this is the colour in use.
pub fn is(now: u16, colour: u16) -> bool {
    step(now, colour).is_none()
}
/// The colour of a screen that gets so much red and blue. Below some 1900 K there is no blue at all.
pub fn seen(red: u16, blue: u16) -> u16 {
    let share = 255.0 * (blue as f64 / red.max(1) as f64).min(1.0);
    // The usual approximation of a black body, the other way round.
    (1000.0 + 100.0 * ((share + 305.044_792_730_7) / 138.517_731_223_1).exp()) as u16
}
/// Which of the colours is the one in use, by what the screen shows.
pub fn in_use(kept: [u16; 3], seen: u16) -> usize {
    (0..kept.len()).min_by_key(|i| kept[*i].abs_diff(seen)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_colour_is_reached_and_none_overshot() {
        // What f.lux was seen to do: steps of 250 K up to 6550 K, and of 500 K above.
        let press = |now: u16, up| match up {
            true => now + if now < 6550 { 250 } else { 500 },
            false => now - if now <= 6550 { 250 } else { 500 },
        };
        for start in [800, 1050, 4050, 5050, 6500, 6550, 9050, 11050] {
            for want in COLOURS {
                let (mut now, mut n) = (start, 0);
                while let Some(up) = step(now, want) {
                    now = press(now, up);
                    n += 1;
                    assert!(n <= 40, "{start} never gets to {want}");
                }
                assert_eq!(COLOURS.into_iter().filter(|c| is(now, *c)).collect::<Vec<_>>(), [want]);
            }
        }
    }

    #[test]
    fn tells_the_colour_from_what_the_screen_gets() {
        // Read from a screen while f.lux was at 4050 K, and when it was off.
        assert!(seen(65535, 42986).abs_diff(4050) < 50, "{}", seen(65535, 42986));
        assert!(seen(65535, 65478) > 6400);
        // A darker screen has the same colour.
        assert!(seen(60571, 39428).abs_diff(4050) < 60);
        assert_eq!(seen(0, 0), seen(65535, 0));

        let kept = [6500, 5050, 4050];
        assert_eq!([6600, 5200, 4000, 1900].map(|k| in_use(kept, k)), [0, 1, 2, 2]);
    }
}
