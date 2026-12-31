//! The batteries Battery Hub knows, from the file it keeps them in. It reads mice, keyboards, headsets and controllers through
//! their own receivers, of which Windows knows nothing.
use crate::bluetooth::{Bluetooth, DeviceKind};
use serde_json::Value;

/// After so many seconds without a new reading a level is no longer worth showing: Battery Hub may have been closed.
const OLD: i64 = 90 * 60;

#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub name: String,
    pub kind: DeviceKind,
    pub percent: u8,
    /// Unix seconds.
    pub at: i64,
}

/// What a device is: what Battery Hub says, or else what its name gives away.
fn kind(said: &str, name: &str) -> DeviceKind {
    let of = |text: &str| {
        let text = text.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
        match () {
            _ if has(&["keyboard", "keypad"]) => DeviceKind::Keyboard,
            _ if has(&["headset", "headphone", "earbud", "airpods", "buds", "cloud", "arctis"]) => DeviceKind::Headphones,
            _ if has(&["controller", "gamepad", "joy-con", "dualsense", "dualshock", "gulikit"]) => DeviceKind::Gamepad,
            _ if has(&["viper", "deathadder", "basilisk", "naga", "g305", "g502", "g703", "g903", "mx master", "aerox"]) => DeviceKind::Mouse,
            _ if has(&["phone", "galaxy", "pixel", "ultra"]) => DeviceKind::Phone,
            _ if has(&["speaker"]) => DeviceKind::Speaker,
            _ if has(&["mouse", "lightspeed", "superlight"]) => DeviceKind::Mouse,
            _ => DeviceKind::Other,
        }
    };
    match of(said) {
        DeviceKind::Other => of(name),
        k => k,
    }
}

/// The devices that are there and have told their level.
pub fn read(json: &str) -> Vec<Reading> {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return vec![] };
    let one = |d: &Value| {
        let text = |k: &str| d.get(k).and_then(Value::as_str).filter(|t| !t.is_empty());
        let is = |k: &str| d.get(k).and_then(Value::as_bool);
        if is("hidden") == Some(true) || is("online") == Some(false) {
            return None;
        }
        let name = text("customName").or(text("product"))?;
        Some(Reading {
            name: name.into(),
            kind: kind(text("customIcon").or(text("deviceType")).unwrap_or_default(), name),
            percent: d.get("lastReading")?.get("capacity")?.as_f64().filter(|p| (0.0..=100.0).contains(p))?.round() as u8,
            at: (d.get("lastReadingAt")?.as_f64()? / 1000.0) as i64,
        })
    };
    v.get("devices").and_then(Value::as_object).into_iter().flat_map(|d| d.values()).filter_map(one).collect()
}

/// Whether an icon in the tray belongs to SignalRGB.
fn by_signal_rgb(pin_key: &str) -> bool {
    pin_key.starts_with("app:signalrgb:")
}
/// The devices whose battery an icon in the tray tells, by what it says when pointed at: "PRO 2 LIGHTSPEED", and under it
/// "40% Battery, Draining", or "Headset: 80%" in a program for batteries. Whoever shows the icon asks the device already, and
/// one more program that asks can make a wireless mouse let go of its buttons.
fn from_icon(pin_key: &str, tip: &str, now: i64) -> Vec<Reading> {
    let program = pin_key.to_lowercase();
    let ours = |after: &str| match by_signal_rgb(&program) {
        // It has other icons too.
        true => after.trim_start().starts_with("Battery"),
        false => program.contains("battery") || tip.to_lowercase().contains("battery"),
    };
    let (mut out, mut above) = (vec![], "");
    for line in tip.lines() {
        let Some((before, after)) = line.split_once('%') else {
            above = line;
            continue;
        };
        let name = before.trim_end().trim_end_matches(|c: char| c.is_ascii_digit());
        let percent = before.trim_end()[name.len()..].parse::<u8>().ok().filter(|p| *p <= 100);
        // The name stands before the level, or else above it.
        let name = [name, above].map(bare).into_iter().find(|n| !n.is_empty());
        if let (Some(percent), Some(name), true) = (percent, name, ours(after)) {
            out.push(Reading { name: name.into(), kind: kind("", name), percent, at: now });
        }
    }
    out
}
/// A name without what leads over to the level: "Mouse" of "Mouse - Battery level: ". Nothing is left of a computer's own battery.
fn bare(name: &str) -> &str {
    let mut name = name.trim();
    loop {
        let was = name;
        name = name.trim_end_matches(|c: char| c.is_whitespace() || ":-–—,;(|=·".contains(c));
        for word in ["battery", "level"] {
            let at = name.len().saturating_sub(word.len());
            if name.get(at..).is_some_and(|end| end.eq_ignore_ascii_case(word)) {
                name = &name[..at];
            }
        }
        if name == was {
            return name;
        }
    }
}
/// The devices all icons in the tray tell of, given as key and text.
pub fn from_tray<'a>(icons: impl Iterator<Item = (&'a str, &'a str)>, now: i64) -> Vec<Reading> {
    let (first, rest): (Vec<_>, Vec<_>) = icons.partition(|(key, _)| by_signal_rgb(key));
    let of = |icons: Vec<(&str, &str)>| icons.into_iter().flat_map(|(key, tip)| from_icon(key, tip, now)).collect::<Vec<_>>();
    joined(of(first), of(rest))
}
/// What one program tells, and of another one only the kinds of devices the first says nothing about: each has its own names, so
/// that a mouse both know would be there twice.
pub fn joined(mut first: Vec<Reading>, more: Vec<Reading>) -> Vec<Reading> {
    let kinds: Vec<_> = first.iter().map(|r| r.kind).collect();
    first.extend(more.into_iter().filter(|r| !kinds.contains(&r.kind)));
    first
}

/// Every device that is there with its battery: those Windows knows, and what Battery Hub adds to them. One that both know is
/// there once, with the level of Windows if it has one.
pub fn batteries(windows: &[Bluetooth], hub: &[Reading], now: i64) -> Vec<Bluetooth> {
    let mut all: Vec<_> = windows.iter().filter(|d| d.connected).cloned().collect();
    for r in hub.iter().filter(|r| now - r.at < OLD) {
        match all.iter_mut().find(|d| d.name == r.name) {
            Some(d) => d.battery = d.battery.or(Some(r.percent)),
            None => all.push(Bluetooth { name: r.name.clone(), connected: true, battery: Some(r.percent), kind: r.kind, ..Default::default() }),
        }
    }
    all.retain(|d| d.battery.is_some());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"settings":{},"devices":{
        "a":{"product":"USB Receiver","customName":"Logitech Pro Lightspeed","online":true,"lastReading":{"capacity":20,"charging":false},"lastReadingAt":1000000},
        "b":{"product":"K70","deviceType":"keyboard","lastReading":{"capacity":71.6},"lastReadingAt":1000000},
        "off":{"product":"Off","online":false,"lastReading":{"capacity":5},"lastReadingAt":1000000},
        "hidden":{"product":"Hidden","hidden":true,"lastReading":{"capacity":5},"lastReadingAt":1000000},
        "silent":{"product":"Silent","lastReading":null},
        "broken":{"product":"Broken","lastReading":{"capacity":400},"lastReadingAt":1000000}}}"#;

    #[test]
    fn reads_what_battery_hub_keeps() {
        let r = read(FILE);
        let got: Vec<_> = r.iter().map(|r| (r.name.as_str(), r.kind, r.percent, r.at)).collect();
        assert_eq!(got, [("Logitech Pro Lightspeed", DeviceKind::Mouse, 20, 1000), ("K70", DeviceKind::Keyboard, 72, 1000)]);
        for nothing in ["", "[]", "{}", r#"{"devices":7}"#, r#"{"devices":{"a":1}}"#] {
            assert_eq!(read(nothing), []);
        }
    }

    #[test]
    fn reads_the_battery_icon_of_signal_rgb() {
        let read = |tip| from_icon("app:signalrgb:any", tip, 7).pop().map(|r| (r.name, r.kind, r.percent, r.at));
        let mouse = |percent| Some(("PRO 2 LIGHTSPEED".to_string(), DeviceKind::Mouse, percent, 7));
        assert_eq!(read("PRO 2 LIGHTSPEED\n40% Battery, Draining"), mouse(40));
        assert_eq!(read("PRO 2 LIGHTSPEED\r\n100% Battery, Charging (Full)"), mouse(100));
        assert_eq!(read("PRO 2 LIGHTSPEED 5% Battery, Draining"), mouse(5));
        for nothing in ["", "SignalRGB", "40% Battery, Draining", "Mouse\n% Battery", "Mouse\n400% Battery", "Mouse\n40% brightness"] {
            assert_eq!(read(nothing), None, "{nothing}");
        }
    }

    #[test]
    fn reads_the_icons_of_other_programs_that_tell_a_battery() {
        let read = |key, tip| from_icon(key, tip, 7).into_iter().map(|r| (r.name, r.percent)).collect::<Vec<_>>();
        let one = |name: &str, percent| vec![(name.to_string(), percent)];
        assert_eq!(read("app:batteryhub-taskbar:3", "Viper V3 Pro: 64% (asleep)"), one("Viper V3 Pro", 64));
        assert_eq!(read("app:other:1", "Arctis Nova – Battery level: 80 %"), one("Arctis Nova", 80));
        assert_eq!(read("app:batteries:1", "Mouse battery 40%\nHeadset battery 90%"), [one("Mouse", 40), one("Headset", 90)].concat());
        // The computer's own battery is no device, and not everything in percent is a battery.
        for (key, tip) in [("app:batterybar:1", "Battery: 45% remaining"), ("app:other:1", "Speakers: 40%"), ("app:other:1", "Battery saver"), ("app:batteryhub:1", "CPU: 300%")] {
            assert_eq!(read(key, tip), [], "{tip}");
        }
    }

    #[test]
    fn signal_rgb_comes_first_and_others_add_what_it_does_not_know() {
        let icons = [("app:batteryhub:1", "G Pro 2 mouse: 38%"), ("app:batteryhub:2", "Arctis: 80%"), ("app:signalrgb:1", "PRO 2 LIGHTSPEED\n40% Battery, Draining")];
        let names = |icons: &[(&'static str, &'static str)]| from_tray(icons.iter().copied(), 7).into_iter().map(|r| (r.name, r.percent)).collect::<Vec<_>>();
        assert_eq!(names(&icons), [("PRO 2 LIGHTSPEED".to_string(), 40), ("Arctis".to_string(), 80)]);
        assert_eq!(names(&icons[..2]), [("G Pro 2 mouse".to_string(), 38), ("Arctis".to_string(), 80)], "and stand in for it when it is closed");
    }

    #[test]
    fn a_device_both_know_is_there_once() {
        let known = |name: &str, connected, battery| Bluetooth { name: name.into(), connected, battery, ..Default::default() };
        let windows = [known("Phone", true, None), known("Buds", true, Some(60)), known("Away", false, Some(9)), known("Pen", true, None)];
        let hub = |name: &str, percent, at| Reading { name: name.into(), kind: DeviceKind::Mouse, percent, at };
        let all = batteries(&windows, &[hub("Phone", 20, 100), hub("Buds", 50, 100), hub("Mouse", 80, 100), hub("Old", 1, 100 - OLD)], 100);
        let got: Vec<_> = all.iter().map(|d| (d.name.as_str(), d.battery.unwrap())).collect();
        assert_eq!(got, [("Phone", 20), ("Buds", 60), ("Mouse", 80)]);
    }
}
