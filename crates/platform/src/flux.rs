//! f.lux, for those who have it in the place of the night light. It has no interface for other programs. What it has are
//! shortcuts: Alt+End switches it off for an hour and on again before that, Alt+PgUp and Alt+PgDn change the brightness, and with
//! Shift the colour. The colours it keeps are in the registry, and what it does can be seen in what Windows sends to the screen.
use crate::{keys, util, Post};
use smooth_core::flux;
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{CreateDCW, DeleteDC};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::ColorSystem::GetDeviceGammaRamp;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_END, VK_MENU, VK_NEXT, VK_PRIOR, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId};

const KEPT: &str = r"Software\Michael Herf\flux\Preferences";
/// The colours on the screen change slowly, so for this long what was asked for counts and not what is seen.
const FADE: Duration = Duration::from_secs(8);
/// After this f.lux comes back by itself.
const PAUSE: Duration = Duration::from_secs(60 * 60);
/// It has written down a new colour after some 10 ms. After this long it is not going to: its shortcuts may be switched off.
const ANSWER: Duration = Duration::from_millis(250);
/// More than there are steps between its warmest colour and its coldest one.
const STEPS: usize = 40;

/// What it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub on: bool,
    /// The colour in use, by day too.
    pub kelvin: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Refresh,
    Switch(bool),
    /// In kelvin.
    Colour(u16),
    Brighter(bool),
    /// Its own window.
    Open,
}

/// Where the f.lux that is running lies.
fn running() -> Option<String> {
    let mut after: Option<HWND> = None;
    while let Ok(h) = unsafe { FindWindowExW(None, after, w!("ytWindow"), None) } {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if let Some(p) = util::process_path(pid).filter(|p| p.to_lowercase().ends_with("\\flux.exe")) {
            return Some(p);
        }
        after = Some(h);
    }
    None
}
/// Where it is installed, for one user or for all.
fn installed() -> Option<String> {
    let of = |folder| Some(format!(r"{}\{}", std::env::var(folder).ok()?, r"FluxSoftware\Flux\flux.exe"));
    ["LOCALAPPDATA", "ProgramFiles(x86)", "ProgramFiles"].into_iter().filter_map(of).find(|p| std::path::Path::new(p).is_file())
}
/// The colours for the day, the evening and the night.
fn kept() -> [u16; 3] {
    let of = |name, usual| util::reg_u32(HKEY_CURRENT_USER, KEPT, name).and_then(|k| k.try_into().ok()).unwrap_or(usual);
    [of("Outdoor", 6500), of("Indoor", 3400), of("Late", 1900)]
}
/// The colour the main screen gets. All screens in one, as `GetDC` has them, say nothing when there are several.
fn seen() -> Option<u16> {
    let screen = util::monitors().into_iter().next()?;
    let mut ramp = [0u16; 768];
    let ok = unsafe {
        let dc = CreateDCW(None, &HSTRING::from(screen.name), None, None);
        let ok = GetDeviceGammaRamp(dc, ramp.as_mut_ptr() as _).as_bool();
        let _ = DeleteDC(dc);
        ok
    };
    ok.then(|| flux::seen(ramp[255], ramp[767]))
}

#[derive(Default)]
struct Flux {
    /// Whether it was switched on or off here, and when.
    asked: Option<(bool, Instant)>,
    /// Which of the kept colours is in use, and when that was sure.
    slot: Option<(usize, Instant)>,
}
impl Flux {
    fn look(&mut self) -> Option<Look> {
        let there = running().is_some();
        if !there && installed().is_none() {
            return None;
        }
        let (kept, seen) = (kept(), seen());
        let fresh = |at: Instant| at.elapsed() < FADE;
        let on = match self.asked {
            Some((on, at)) if fresh(at) => on,
            // It may have been switched on again elsewhere, and then the screen gets less blue.
            Some((false, at)) if there && at.elapsed() < PAUSE => seen.is_some_and(|k| k < 6000),
            _ => there,
        };
        let slot = match self.slot {
            Some((i, at)) if fresh(at) || !on => i,
            _ => seen.map_or(0, |k| flux::in_use(kept, k)),
        };
        Some(Look { on, kelvin: kept[slot] })
    }
    /// The shortcut only says "the other way", so it is pressed only when that is the right one.
    fn switch(&mut self, on: bool) {
        let Some(now) = self.look().filter(|l| l.on != on) else { return };
        // While it is off, the screen does not tell which colour it will come back with.
        self.slot = kept().iter().position(|k| *k == now.kelvin).map(|i| (i, Instant::now()));
        let done = match running() {
            Some(_) => keys::shortcut(&[VK_MENU], VK_END),
            None => installed().is_some_and(|p| util::run(&p, "/noshow", false)),
        };
        if done {
            self.asked = Some((on, Instant::now()));
        }
    }
    /// Press until it is there. Which of its colours f.lux takes for the one in use shows with the first press.
    fn colour(&mut self, want: u16) {
        self.switch(true);
        let Some(mut now) = self.look().map(|l| l.kelvin) else { return };
        for _ in 0..STEPS {
            let Some(up) = flux::step(now, want) else { return };
            let before = kept();
            if !keys::shortcut(&[VK_MENU, VK_SHIFT], if up { VK_PRIOR } else { VK_NEXT }) {
                return;
            }
            let start = Instant::now();
            let changed = loop {
                std::thread::sleep(Duration::from_millis(4));
                let after = kept();
                if let Some(i) = (0..3).find(|i| after[*i] != before[*i]) {
                    break Some((i, after[i]));
                }
                if start.elapsed() > ANSWER {
                    break None;
                }
            };
            let Some((i, k)) = changed else { return };
            (now, self.slot) = (k, Some((i, Instant::now())));
        }
    }
    fn answer(&mut self, ask: Ask) {
        match ask {
            Ask::Refresh => {}
            Ask::Switch(on) => self.switch(on),
            Ask::Colour(k) => self.colour(k),
            Ask::Brighter(up) => {
                keys::shortcut(&[VK_MENU], if up { VK_PRIOR } else { VK_NEXT });
            }
            Ask::Open => {
                if let Some(p) = running().or_else(installed) {
                    util::run(&p, "", false);
                }
            }
        }
    }
}

/// Does and tells all that away from the interface, and sleeps until it is asked. `None` if there is no f.lux.
pub fn start(post: Post<Option<Look>>) -> Sender<Ask> {
    let (tx, rx) = channel::<Ask>();
    util::thread("f.lux", move || {
        let mut f = Flux::default();
        while let Ok(first) = rx.recv() {
            // What was picked meanwhile makes the answers before it old ones.
            for ask in std::iter::once(first).chain(rx.try_iter()) {
                f.answer(ask);
            }
            post(f.look());
        }
    });
    tx
}
