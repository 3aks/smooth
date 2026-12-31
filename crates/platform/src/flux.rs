//! f.lux, for those who have it in the place of the night light. It has no interface for other programs. What it has is a
//! shortcut, Alt+End, which switches it off for an hour and on again before that, and what it does can be seen in the colours
//! Windows sends to the screen.
use crate::{keys, util};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC};
use windows::Win32::UI::ColorSystem::GetDeviceGammaRamp;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_END, VK_MENU};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId};

/// The colours change slowly, so for this long what was asked for counts and not what is seen.
const FADE: Duration = Duration::from_secs(8);
/// After this f.lux comes back by itself.
const PAUSE: Duration = Duration::from_secs(60 * 60);
/// What was asked of it last, and when.
static ASKED: Mutex<Option<(bool, Instant)>> = Mutex::new(None);

/// Where the f.lux that is running lies.
fn program() -> Option<String> {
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
/// Whether the screen gets clearly less blue than red.
fn warm() -> bool {
    let mut ramp = [0u16; 768];
    let ok = unsafe {
        let dc = GetDC(None);
        let ok = GetDeviceGammaRamp(dc, ramp.as_mut_ptr() as _).as_bool();
        ReleaseDC(None, dc);
        ok
    };
    ok && (ramp[767] as f32) < ramp[255] as f32 * 0.97
}
/// Whether it colours the screen now, which by day it does not. `None` if it is not running.
pub fn get() -> Option<bool> {
    program()?;
    let asked = *ASKED.lock().unwrap();
    Some(asked.filter(|(_, at)| at.elapsed() < FADE).map_or_else(warm, |(on, _)| on))
}
/// `false` if it is not running. The shortcut only says "the other way", so it is pressed only when that is sure to be the right
/// one. When it was not switched off here, it may be day or it may be off for longer: then its window opens.
pub fn switch(on: bool) -> bool {
    let Some(path) = program() else { return false };
    if get() == Some(on) {
        return true;
    }
    let ours = matches!(*ASKED.lock().unwrap(), Some((false, at)) if at.elapsed() < PAUSE);
    if (!on || ours) && keys::shortcut(&[VK_MENU], VK_END) {
        *ASKED.lock().unwrap() = Some((on, Instant::now()));
    } else if on {
        util::run(&path, "", false);
    }
    true
}
