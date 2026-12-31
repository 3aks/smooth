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

/// What the battery icon of SignalRGB says of its device: "PRO 2 LIGHTSPEED", and under it "40% Battery, Draining". SignalRGB asks
/// the device already, and a second program that asks can make a wireless mouse let go of its buttons.
pub fn signal_rgb(pin_key: &str, tip: &str, now: i64) -> Option<Reading> {
    if !pin_key.starts_with("app:signalrgb:") {
        return None;
    }
    let (before, after) = tip.rsplit_once('%')?;
    let name = before.trim_end_matches(|c: char| c.is_ascii_digit());
    let percent = before[name.len()..].parse().ok().filter(|p| *p <= 100)?;
    let name = name.trim();
    let ours = after.trim_start().starts_with("Battery") && !name.is_empty();
    ours.then(|| Reading { name: name.into(), kind: kind("", name), percent, at: now })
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
        let read = |tip| signal_rgb("app:signalrgb:any", tip, 7).map(|r| (r.name, r.kind, r.percent, r.at));
        let mouse = |percent| Some(("PRO 2 LIGHTSPEED".to_string(), DeviceKind::Mouse, percent, 7));
        assert_eq!(read("PRO 2 LIGHTSPEED\n40% Battery, Draining"), mouse(40));
        assert_eq!(read("PRO 2 LIGHTSPEED\r\n100% Battery, Charging (Full)"), mouse(100));
        assert_eq!(read("PRO 2 LIGHTSPEED 5% Battery, Draining"), mouse(5));
        for nothing in ["", "SignalRGB", "40% Battery, Draining", "Mouse\n% Battery", "Mouse\n400% Battery", "Mouse\n40% brightness"] {
            assert_eq!(read(nothing), None, "{nothing}");
        }
        assert_eq!(signal_rgb("app:other:1", "Mouse\n40% Battery, Draining", 7), None);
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
