//! Tells when a download is complete, from what happens to the names in the folder for them.
use crate::Post;
use smooth_core::downloads::{complete, finished};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows::core::*;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::UI::Shell::FOLDERID_Downloads;

#[derive(Clone, Debug, PartialEq)]
pub struct Download {
    pub path: String,
    pub bytes: u64,
}

/// Names that changed: what happened, and to which.
fn changes(b: &[u8]) -> Vec<(FILE_ACTION, String)> {
    let word = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?));
    let (mut at, mut out) = (0, vec![]);
    while let (Some(next), Some(action), Some(len)) = (word(at), word(at + 4), word(at + 8)) {
        let Some(name) = b.get(at + 12..at + 12 + len as usize) else { break };
        out.push((FILE_ACTION(action), String::from_utf16_lossy(&name.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>())));
        if next == 0 {
            break;
        }
        at += next as usize;
    }
    out
}

/// Which watch is the present one. Those before it end with the next change they hear of.
static WATCH: AtomicU32 = AtomicU32::new(0);
pub fn stop() {
    WATCH.fetch_add(1, Relaxed);
}
/// Sleeps until something in the folders changes: in the one for downloads, and in the list of AB Download Manager if there is
/// one, which also puts files elsewhere.
pub fn watch(post: Post<Download>) {
    let me = WATCH.fetch_add(1, Relaxed) + 1;
    if let Some(list) = std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(r".abdm\config\download_db\downloadlist")).filter(|d| d.is_dir()) {
        let post = post.clone();
        crate::util::thread("AB downloads", move || {
            let mut last = String::new();
            follow(&list, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE, me, |action, name| {
                if action == FILE_ACTION_REMOVED || !name.ends_with(".json") {
                    return;
                }
                let Some((path, bytes)) = std::fs::read_to_string(list.join(name)).ok().and_then(|t| finished(&t, crate::util::now())) else { return };
                // One change is written in several steps.
                if path != last {
                    last = path.clone();
                    post(Download { path, bytes });
                }
            });
        });
    }
    crate::util::thread("downloads", move || {
        let Some(dir): Option<PathBuf> = crate::apps::known_dir(&FOLDERID_Downloads) else { return };
        let mut from = String::new();
        follow(&dir, FILE_NOTIFY_CHANGE_FILE_NAME, me, |action, name| match action {
            FILE_ACTION_RENAMED_OLD_NAME => from = name,
            FILE_ACTION_RENAMED_NEW_NAME if complete(&std::mem::take(&mut from), &name) => {
                let path = dir.join(name);
                if let Ok(m) = path.metadata() {
                    post(Download { path: path.to_string_lossy().into_owned(), bytes: m.len() });
                }
            }
            _ => {}
        });
    });
}
/// Tells what happens in a folder, for as long as this is the present watch.
fn follow(dir: &Path, what: FILE_NOTIFY_CHANGE, me: u32, mut tell: impl FnMut(FILE_ACTION, String)) {
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    let Ok(folder) = (unsafe { CreateFileW(&HSTRING::from(dir.as_os_str()), FILE_LIST_DIRECTORY.0, share, None, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, None) }) else { return };
    // Windows wants it aligned like this.
    let mut buffer = vec![0u32; 4096];
    loop {
        let mut n = 0;
        let r = unsafe { ReadDirectoryChangesW(folder, buffer.as_mut_ptr().cast(), size_of_val(&buffer[..]) as u32, false, what, Some(&mut n), None, None) };
        if r.is_err() || WATCH.load(Relaxed) != me {
            break;
        }
        let bytes: Vec<u8> = buffer.iter().flat_map(|w| w.to_le_bytes()).take(n as usize).collect();
        changes(&bytes).into_iter().for_each(|(action, name)| tell(action, name));
    }
    unsafe {
        let _ = CloseHandle(folder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hears_of_a_file_that_is_written() {
        let dir = std::env::temp_dir().join(format!("smooth-follow-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let (at, me) = (dir.clone(), WATCH.load(Relaxed));
        std::thread::spawn(move || follow(&at, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE, me, |_, name| drop(tx.send(name))));
        // As AB Download Manager does it: under another name first. Again until the watch has begun.
        let heard = (0..50).any(|_| {
            std::fs::write(dir.join("7.tmp"), "{}").unwrap();
            std::fs::rename(dir.join("7.tmp"), dir.join("7.json")).unwrap();
            std::iter::from_fn(|| rx.recv_timeout(std::time::Duration::from_millis(100)).ok()).any(|n| n == "7.json")
        });
        let _ = std::fs::remove_dir_all(&dir);
        assert!(heard);
    }
    #[test]
    fn reads_what_windows_writes_down() {
        let entry = |next: u32, action: u32, name: &str| {
            let name: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
            [&next.to_le_bytes()[..], &action.to_le_bytes(), &(name.len() as u32).to_le_bytes(), &name].concat()
        };
        let two = [entry(16, 4, "ab"), entry(0, 5, "ż.pdf")].concat();
        assert_eq!(changes(&two), [(FILE_ACTION_RENAMED_OLD_NAME, "ab".into()), (FILE_ACTION_RENAMED_NEW_NAME, "ż.pdf".into())]);
        assert!(changes(&[]).is_empty() && changes(&two[..9]).is_empty());
        assert_eq!(changes(&two[..20]).len(), 1, "cut off in the middle");
    }
}
