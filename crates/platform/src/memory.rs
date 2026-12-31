//! Takes memory back from programs that hold on to more than they use. Adapted from the fork of 123gg456atonix, which has it from
//! MemoryOptimizer (sarasen33pl-bit, MIT). Unlike there, what Windows keeps of files is left alone: throwing that away needs an
//! administrator, and all of it would have to be read from the disk again.
use crate::wins;
use std::mem::size_of;
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA};

fn free() -> u64 {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { GlobalMemoryStatusEx(&mut m) }.map_or(0, |()| m.ullAvailPhys)
}
/// The processes that run now, by number and by the one that started them.
fn processes() -> Vec<(u32, u32)> {
    let mut all = vec![];
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return all };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more {
            all.push((e.th32ProcessID, e.th32ParentProcessID));
            more = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    all
}
/// Those to leave alone: the program in front and what it has started, which would stutter while it fetches its memory again.
fn spared(all: &[(u32, u32)], front: u32) -> Vec<u32> {
    let mut out = vec![0, 4, front];
    // Numbers are used again, so that this could go in circles; what is there already is not added once more.
    let mut i = 2;
    while front != 0 && i < out.len() {
        let children: Vec<_> = all.iter().filter(|(p, parent)| *parent == out[i] && !out.contains(p)).map(|(p, _)| *p).collect();
        out.extend(children);
        i += 1;
    }
    out
}

/// Ask every program of the user to let go of what it does not need right now, and tell how many bytes came free. What a program
/// needs after all it gets back from memory, not from the disk, as long as nobody else took it. Takes some tenths of a second.
pub fn clean() -> u64 {
    let before = free();
    let all = processes();
    let front = wins::pid(HWND(wins::foreground() as _));
    let spared = spared(&all, front);
    for (id, _) in all.iter().filter(|(id, _)| !spared.contains(id)) {
        unsafe {
            // Those of Windows and of other users do not open, and stay as they are.
            if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA, false, *id) {
                let _ = K32EmptyWorkingSet(h);
                let _ = CloseHandle(h);
            }
        }
    }
    free().saturating_sub(before)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_in_front_keeps_its_memory() {
        // A game, which its launcher started, with a helper of its own; and two that only claim to have started each other.
        let all = [(10, 1), (20, 10), (30, 20), (40, 10), (50, 60), (60, 50)];
        assert_eq!(spared(&all, 20), [0, 4, 20, 30]);
        assert_eq!(spared(&all, 50), [0, 4, 50, 60]);
        assert_eq!(spared(&all, 0), [0, 4, 0], "with nothing in front all are asked");
    }
    #[test]
    fn finds_the_processes() {
        assert!(processes().iter().any(|(p, _)| *p == std::process::id()));
        assert!(free() > 0);
    }
}
