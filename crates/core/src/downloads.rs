//! When a download is complete. Browsers write to a file with an ending of their own and give it its name at the end.

const UNFINISHED: [&str; 7] = [".crdownload", ".part", ".partial", ".opdownload", ".download", ".!ut", ".!qb"];

fn unfinished(name: &str) -> bool {
    let name = name.to_lowercase();
    UNFINISHED.iter().any(|e| name.ends_with(e)) || name.ends_with(".tmp")
}
/// Whether opening the file starts something, which nobody should do by a click on what has just come up in the pill.
pub fn starts_something(name: &str) -> bool {
    // Also what is carried out by another program, and disks, which show up as a drive.
    const PROGRAMS: &str = "exe com scr pif cpl msc msi msp msix msixbundle appx appxbundle appinstaller application appref-ms \
        bat cmd ps1 psm1 vbs vbe js jse wsf wsh ws wsc sct hta chm jar jnlp py pyw ahk xll reg inf diagcab \
        lnk url rdp website library-ms search-ms settingcontent-ms iso img vhd vhdx";
    name.rsplit_once('.').is_some_and(|(_, end)| PROGRAMS.split_whitespace().any(|p| p == end.trim_end().to_lowercase()))
}
/// Whether a file that was called `from` and is now called `to` has just been downloaded.
pub fn complete(from: &str, to: &str) -> bool {
    unfinished(from) && !unfinished(to)
}

/// A file AB Download Manager has just finished, from what it writes down about it: where it is and how big. It is told of
/// `now`, in Unix seconds, and not again when the list is tidied up later.
pub fn finished(json: &str, now: i64) -> Option<(String, u64)> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let text = |k: &str| v.get(k)?.as_str().filter(|t| !t.is_empty());
    let done = v.get("completeTime")?.as_i64()? / 1000;
    let new = text("status") == Some("Completed") && (0..60).contains(&(now - done).max(0));
    let path = format!("{}\\{}", text("folder")?.trim_end_matches(['\\', '/']), text("name")?);
    new.then(|| (path, v.get("contentLength").and_then(|n| n.as_u64()).unwrap_or(0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn programs_are_not_opened_by_a_click() {
        assert!(["setup.exe", "photo.jpg.SCR", "tool.PS1", "game.url", "disk.iso"].iter().all(|n| starts_something(n)));
        assert!(["report.pdf", "exe", "notes.exe.txt", "archive.zip"].iter().all(|n| !starts_something(n)));
    }
    #[test]
    fn reads_what_ab_download_manager_has_finished() {
        let file = |status: &str, done: &str| format!(r#"{{"type":"http","id":7,"folder":"D:\\Files\\","name":"a.zip","contentLength":3011479,"status":"{status}","completeTime":{done}}}"#);
        assert_eq!(finished(&file("Completed", "1000000"), 1003), Some((r"D:\Files\a.zip".into(), 3_011_479)));
        assert_eq!(finished(&file("Completed", "1000000"), 1100), None, "long ago");
        for other in [file("Downloading", "null"), file("Paused", "1000000"), String::new(), "{}".into()] {
            assert_eq!(finished(&other, 1003), None, "{other}");
        }
    }
    #[test]
    fn complete_when_it_gets_its_name() {
        assert!(complete("Unconfirmed 482913.crdownload", "report.pdf"));
        assert!(complete("setup.x7Kd.exe.part", "setup.exe"));
        assert!(!complete("Unconfirmed 482913.crdownload", "report.pdf.crdownload"), "still on its way");
        assert!(!complete("report.pdf", "report (old).pdf"), "somebody tidies up");
        assert!(!complete("~WRL0001.tmp", "~WRL0002.tmp"));
    }
}
