//! Pictures of the desktop that follow the sun: where it stands is worked out here, from the date and the place, and nobody is
//! asked. The themes are those of WinDynamicDesktop: a folder of pictures with a `theme.json` that says which belong to the
//! sunrise, the day, the sunset and the night.
use serde_json::Value;
use std::f64::consts::{PI, TAU};

const DAY: f64 = 86_400.0;
/// Between these heights, in degrees, the sun rises or sets as far as the pictures are concerned.
const LOW: f64 = -6.0;
const HIGH: f64 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Sunrise,
    Day,
    Sunset,
    Night,
}

/// When the sun is highest at this place around that time, and for how long before and after it is above a height, in seconds.
/// The usual formulas, right to a minute or two.
fn noon(at: f64, lat: f64, lon: f64) -> (f64, impl Fn(f64) -> f64) {
    // Days since noon on 1 January 2000.
    let days = at / DAY - 10_957.5;
    let west = -lon.to_radians();
    let n = (days - 0.0009 - west / TAU).round();
    let transit = 0.0009 + west / TAU + n;
    let m = (357.5291 + 0.985_600_28 * transit).to_radians();
    let centre = (1.9148 * m.sin() + 0.02 * (2.0 * m).sin() + 0.0003 * (3.0 * m).sin()).to_radians();
    let l = m + centre + 102.9372_f64.to_radians() + PI;
    let up = (l.sin() * 23.4397_f64.to_radians().sin()).asin();
    let noon = (transit + 0.0053 * m.sin() - 0.0069 * (2.0 * l).sin() + 10_957.5) * DAY;
    let lat = lat.clamp(-89.9, 89.9).to_radians();
    // Near the poles it stays above or below for the whole day.
    (noon, move |height: f64| ((height.to_radians().sin() - lat.sin() * up.sin()) / (lat.cos() * up.cos())).clamp(-1.0, 1.0).acos() / TAU * DAY)
}
/// The part of the day it is, when that began and when it ends. In Unix seconds, as everything here.
pub fn part(at: i64, lat: f64, lon: f64) -> (Part, i64, i64) {
    let at = at as f64;
    let mut all = vec![];
    for day in -1..=2 {
        let (noon, above) = noon(at + day as f64 * DAY, lat, lon);
        let (long, short) = (above(LOW), above(HIGH));
        all.extend([(noon - long, Part::Sunrise), (noon - short, Part::Day), (noon + short, Part::Sunset), (noon + long, Part::Night)]);
    }
    // One that takes no time, as the night in summer far up north, is none.
    let now = all.windows(2).find(|w| w[0].0 <= at && at < w[1].0);
    now.map_or((Part::Day, at as i64, (at + DAY) as i64), |w| (w[0].1, w[0].0 as i64, w[1].0 as i64))
}

/// Which pictures a theme has for which part of the day.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Theme {
    /// With a `*` where the number belongs.
    file: String,
    /// In the order of [`Part`].
    parts: [Vec<u32>; 4],
}
impl Theme {
    pub fn read(json: &str) -> Option<Theme> {
        let v: Value = serde_json::from_str(json).ok()?;
        let file = v.get("imageFilename")?.as_str()?;
        // It comes from elsewhere, and must not lead out of its folder.
        if !file.contains('*') || file.contains(['/', '\\', ':']) {
            return None;
        }
        let list = |k: &str| v.get(k).and_then(Value::as_array).into_iter().flatten().filter_map(|n| n.as_u64()?.try_into().ok()).collect();
        let parts = ["sunriseImageList", "dayImageList", "sunsetImageList", "nightImageList"].map(list);
        parts.iter().any(|p: &Vec<u32>| !p.is_empty()).then(|| Theme { file: file.into(), parts })
    }
    /// The picture for now, by the name of its file, and when the next one is due.
    pub fn picture(&self, at: i64, lat: f64, lon: f64) -> (String, i64) {
        let (part, from, to) = part(at, lat, lon);
        // Some themes have none for the sunrise and the sunset, and a few only one for everything.
        let nearest = match part {
            Part::Sunrise | Part::Sunset => [part, Part::Day, Part::Night],
            Part::Day => [part, Part::Sunrise, Part::Night],
            Part::Night => [part, Part::Sunset, Part::Day],
        };
        let all = self.parts.iter();
        let list = nearest.iter().map(|p| &self.parts[*p as usize]).chain(all).find(|l| !l.is_empty());
        let list = list.map_or(&[][..], |l| l);
        let (n, long) = (list.len().max(1) as i64, (to - from).max(1));
        let i = ((at - from) * n / long).clamp(0, n - 1);
        let next = from + (long * (i + 1) + n - 1) / n;
        (self.file.replace('*', &list.get(i as usize).copied().unwrap_or(1).to_string()), next.max(at + 1))
    }
}

/// The place WinDynamicDesktop was told, from its own settings.
pub fn place(settings: &str) -> Option<(f64, f64)> {
    let v: Value = serde_json::from_str(settings).ok()?;
    let of = |k: &str, most: f64| v.get(k)?.as_f64().filter(|d| d.abs() <= most);
    of("latitude", 90.0).zip(of("longitude", 180.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 21 June 2026, midnight UTC.
    const JUNE: i64 = 1_782_000_000;
    const GREENWICH: (f64, f64) = (51.48, 0.0);

    fn near(a: i64, b: i64, minutes: i64) -> bool {
        (a - b).abs() <= minutes * 60
    }

    #[test]
    fn knows_where_the_sun_stands() {
        // From an almanac: civil dawn in Greenwich at 02:55, noon at 13:02 in summer time, dusk at 21:09, all but the noon in UTC.
        let (lat, lon) = GREENWICH;
        let (p, dawn, _) = part(JUNE + 3 * 3600 + 600, lat, lon);
        assert!(p == Part::Sunrise && near(dawn, JUNE + 2 * 3600 + 55 * 60, 5), "{p:?} {}", dawn - JUNE);
        let (p, from, to) = part(JUNE + 12 * 3600, lat, lon);
        assert!(p == Part::Day && near((from + to) / 2, JUNE + 12 * 3600 + 2 * 60, 3));
        let (p, dusk, dawn) = part(JUNE + 23 * 3600, lat, lon);
        assert!(p == Part::Night && near(dusk, JUNE + 21 * 3600 + 9 * 60, 5) && near(dawn, JUNE + 86_400 + 2 * 3600 + 55 * 60, 5));
        // On the other side of the world it is day then.
        assert_eq!(part(JUNE + 1800, -36.85, 174.76).0, Part::Day);
    }
    #[test]
    fn every_moment_has_its_part_everywhere() {
        for (lat, lon) in [(0.0, 0.0), GREENWICH, (69.65, 18.96), (-77.85, 166.67), (90.0, 0.0), (40.7, -179.9), (40.7, 180.0)] {
            for hour in 0..366 * 24 {
                let at = JUNE + hour * 3600;
                let (_, from, to) = part(at, lat, lon);
                assert!(from <= at && at <= to && to - from <= 2 * 86_400, "{lat} {lon} {hour}");
            }
        }
        // Tromsø in June and in December.
        assert_eq!(part(JUNE, 69.65, 18.96).0, Part::Sunrise, "past its lowest, and it did not get dark");
        assert_ne!(part(JUNE + 183 * 86_400 + 11 * 3600, 69.65, 18.96).0, Part::Day);
    }

    const THEME: &str = r#"{"imageFilename":"Big_Sur_*.jpg","sunriseImageList":[3,4],"dayImageList":[1,5,6],"sunsetImageList":[7,8],"nightImageList":[2]}"#;

    #[test]
    fn the_pictures_come_in_order_and_each_on_time() {
        let t = Theme::read(THEME).unwrap();
        let (mut at, mut seen) = (JUNE + 12 * 3600, vec![]);
        while at < JUNE + 36 * 3600 {
            let (name, next) = t.picture(at, GREENWICH.0, GREENWICH.1);
            assert!(next > at);
            seen.push(name.trim_start_matches("Big_Sur_").trim_end_matches(".jpg").to_string());
            // It stays until just before the next one.
            assert_eq!(t.picture(next - 1, GREENWICH.0, GREENWICH.1).0, name);
            at = next;
        }
        seen.dedup();
        assert_eq!(seen, ["5", "6", "7", "8", "2", "3", "4", "1", "5"]);
    }
    #[test]
    fn a_theme_may_have_less_but_not_lead_elsewhere() {
        let two = Theme::read(r#"{"imageFilename":"a*.png","dayImageList":[1],"nightImageList":[2]}"#).unwrap();
        let of = |hour: i64| two.picture(JUNE + hour * 3600, GREENWICH.0, GREENWICH.1).0;
        assert_eq!([of(3), of(12), of(20), of(23)], ["a1.png", "a1.png", "a1.png", "a2.png"]);
        for bad in [
            "",
            "{}",
            r#"{"imageFilename":"a*.png"}"#,
            r#"{"imageFilename":"..\\*.png","dayImageList":[1]}"#,
            r#"{"imageFilename":"C:*","dayImageList":[1]}"#,
            r#"{"imageFilename":"a.png","dayImageList":[1]}"#,
        ] {
            assert_eq!(Theme::read(bad), None, "{bad}");
        }
    }
    #[test]
    fn takes_over_the_place() {
        assert_eq!(place(r#"{"latitude":51.48,"longitude":-0.5}"#), Some((51.48, -0.5)));
        assert_eq!([r#"{"latitude":null,"longitude":1}"#, r#"{"latitude":200,"longitude":1}"#, "x"].map(place), [None; 3]);
    }
}
