//! Native "Open" / "Save as" file dialogs, without extra libraries:
//! the common dialogs on Windows, and the system's own file window (through `osascript`) on macOS.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Mutex;

/// Folder the last dialog was in, so the next one starts there.
static LAST_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);

/// A file type choice: label and extensions (without dots), e.g. ("Pictures", &["png", "jpg"]).
pub type Filter<'a> = (&'a str, &'a [&'a str]);

/// A file window that is open. Ask `poll` every frame.
pub struct Pending(Receiver<Option<PathBuf>>);

impl Pending {
    /// `None` while the user is still choosing, then what they chose (`Some(None)` = cancelled).
    pub fn poll(&self) -> Option<Option<PathBuf>> {
        match self.0.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(None),
        }
    }
}

struct Ask {
    title: String,
    /// Label and extensions of each file type.
    filters: Vec<(String, Vec<String>)>,
    default_name: Option<String>,
    dir: Option<PathBuf>,
}

impl Ask {
    fn new(title: &str, filters: &[Filter], default_name: Option<&str>) -> Ask {
        Ask {
            title: title.into(),
            filters: filters.iter().map(|(l, e)| (l.to_string(), e.iter().map(|e| e.to_string()).collect())).collect(),
            default_name: default_name.map(|n| n.to_string()),
            dir: LAST_DIR.lock().unwrap().clone(),
        }
    }
    fn start(self) -> Pending {
        let (tx, rx) = channel();
        let run = move || {
            let r = imp::dialog(&self);
            remember(&r);
            let _ = tx.send(r);
        };
        // Windows: the dialog belongs to our window, so it runs right here.
        // macOS: it is a program of its own, and our window must stay alive while it is open.
        if cfg!(windows) {
            run();
        } else {
            std::thread::spawn(run);
        }
        Pending(rx)
    }
}

/// Ask the user to pick a file to open.
pub fn open_file(title: &str, filters: &[Filter]) -> Pending {
    Ask::new(title, filters, None).start()
}

/// Ask where to save a file. `default_name` is the suggested file name (with extension).
pub fn save_file(title: &str, filters: &[Filter], default_name: &str, start_dir: Option<&Path>) -> Pending {
    if let Some(d) = start_dir {
        let mut last = LAST_DIR.lock().unwrap();
        if last.is_none() {
            let _ = std::fs::create_dir_all(d);
            *last = Some(d.to_path_buf());
        }
    }
    Ask::new(title, filters, Some(default_name)).start()
}

fn remember(r: &Option<PathBuf>) {
    if let Some(p) = r {
        if let Some(d) = p.parent() {
            *LAST_DIR.lock().unwrap() = Some(d.to_path_buf());
        }
    }
}

/// Open Explorer (or the Finder) with this file selected.
pub fn show_in_folder(p: &Path) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(format!("/select,{}", p.display())).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("/usr/bin/open").arg("-R").arg(p).spawn();
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = p;
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};

    #[repr(C)]
    #[allow(non_snake_case)]
    struct OpenFileNameW {
        lStructSize: u32,
        hwndOwner: isize,
        hInstance: isize,
        lpstrFilter: *const u16,
        lpstrCustomFilter: *mut u16,
        nMaxCustFilter: u32,
        nFilterIndex: u32,
        lpstrFile: *mut u16,
        nMaxFile: u32,
        lpstrFileTitle: *mut u16,
        nMaxFileTitle: u32,
        lpstrInitialDir: *const u16,
        lpstrTitle: *const u16,
        Flags: u32,
        nFileOffset: u16,
        nFileExtension: u16,
        lpstrDefExt: *const u16,
        lCustData: isize,
        lpfnHook: usize,
        lpTemplateName: *const u16,
        pvReserved: usize,
        dwReserved: u32,
        FlagsEx: u32,
    }

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32;
        fn GetSaveFileNameW(ofn: *mut OpenFileNameW) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetActiveWindow() -> isize;
    }

    const OFN_OVERWRITEPROMPT: u32 = 0x2;
    const OFN_HIDEREADONLY: u32 = 0x4;
    const OFN_NOCHANGEDIR: u32 = 0x8;
    const OFN_PATHMUSTEXIST: u32 = 0x800;
    const OFN_FILEMUSTEXIST: u32 = 0x1000;
    const OFN_EXPLORER: u32 = 0x80000;

    fn wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn dialog(ask: &Ask) -> Option<PathBuf> {
        let save = ask.default_name.is_some();
        // "Label (*.a;*.b)\0*.a;*.b\0...\0\0"
        let mut filter: Vec<u16> = Vec::new();
        for (label, exts) in &ask.filters {
            let pats: Vec<String> = exts.iter().map(|e| format!("*.{e}")).collect();
            let pats = pats.join(";");
            filter.extend(std::ffi::OsStr::new(&format!("{label} ({pats})")).encode_wide());
            filter.push(0);
            filter.extend(std::ffi::OsStr::new(&pats).encode_wide());
            filter.push(0);
        }
        filter.extend(std::ffi::OsStr::new("All files (*.*)").encode_wide());
        filter.push(0);
        filter.extend(std::ffi::OsStr::new("*.*").encode_wide());
        filter.push(0);
        filter.push(0);

        let mut file = vec![0u16; 4096];
        if let Some(n) = &ask.default_name {
            let w: Vec<u16> = std::ffi::OsStr::new(n).encode_wide().take(4000).collect();
            file[..w.len()].copy_from_slice(&w);
        }
        let title_w = wide(&ask.title);
        let dir_w = ask.dir.as_ref().map(|d| {
            let mut v: Vec<u16> = d.as_os_str().encode_wide().collect();
            v.push(0);
            v
        });
        let def_ext = ask.filters.first().and_then(|f| f.1.first()).map(|e| wide(e));

        let mut ofn: OpenFileNameW = unsafe { std::mem::zeroed() };
        ofn.lStructSize = std::mem::size_of::<OpenFileNameW>() as u32;
        ofn.hwndOwner = unsafe { GetActiveWindow() };
        ofn.lpstrFilter = filter.as_ptr();
        ofn.nFilterIndex = 1;
        ofn.lpstrFile = file.as_mut_ptr();
        ofn.nMaxFile = file.len() as u32;
        ofn.lpstrTitle = title_w.as_ptr();
        ofn.lpstrInitialDir = dir_w.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null());
        ofn.lpstrDefExt = def_ext.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null());
        // NOCHANGEDIR: the dialog must not move our working folder (projects live there).
        ofn.Flags = OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_HIDEREADONLY | OFN_PATHMUSTEXIST;
        ofn.Flags |= if save { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST };

        let ok = unsafe {
            if save {
                GetSaveFileNameW(&mut ofn)
            } else {
                GetOpenFileNameW(&mut ofn)
            }
        };
        if ok == 0 {
            return None;
        }
        let len = file.iter().position(|&c| c == 0).unwrap_or(file.len());
        if len == 0 {
            return None;
        }
        Some(PathBuf::from(OsString::from_wide(&file[..len])))
    }
}

/// macOS: "choose file" windows, shown by the system's `osascript`.
/// The texts go in as arguments, so quotes in a name can't break the script.
#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use std::process::Command;

    const OPEN: &str = r#"on run argv
  activate
  set t to item 1 of argv
  set d to item 2 of argv
  if item 3 of argv is "pictures" then
    if d is "" then return POSIX path of (choose file with prompt t of type {"public.image"})
    return POSIX path of (choose file with prompt t of type {"public.image"} default location (POSIX file d))
  end if
  if d is "" then return POSIX path of (choose file with prompt t)
  return POSIX path of (choose file with prompt t default location (POSIX file d))
end run"#;

    const SAVE: &str = r#"on run argv
  activate
  set t to item 1 of argv
  set d to item 2 of argv
  set n to item 3 of argv
  if d is "" then return POSIX path of (choose file name with prompt t default name n)
  return POSIX path of (choose file name with prompt t default name n default location (POSIX file d))
end run"#;

    pub fn dialog(ask: &Ask) -> Option<PathBuf> {
        let dir = ask.dir.as_ref().filter(|d| d.is_dir()).map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
        let third = match &ask.default_name {
            Some(n) => n.clone(),
            // Only pictures can be filtered: the Mac doesn't know our other file types.
            None if ask.filters.iter().all(|f| f.1.iter().any(|e| e == "png")) => "pictures".into(),
            None => String::new(),
        };
        let script = if ask.default_name.is_some() { SAVE } else { OPEN };
        let out = Command::new("/usr/bin/osascript").arg("-e").arg(script).arg(&ask.title).arg(dir).arg(third).output().ok()?;
        if !out.status.success() {
            return None; // cancelled
        }
        let text = String::from_utf8(out.stdout).ok()?;
        let path = text.trim_end_matches('\n');
        if path.is_empty() {
            return None;
        }
        Some(with_ext(PathBuf::from(path), ask))
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod imp {
    use super::*;
    pub fn dialog(_ask: &Ask) -> Option<PathBuf> {
        None
    }
}

/// Saving: add the file type if the user typed a name without it.
#[cfg_attr(windows, allow(dead_code))]
fn with_ext(p: PathBuf, ask: &Ask) -> PathBuf {
    let Some(ext) = ask.filters.first().and_then(|f| f.1.first()).filter(|_| ask.default_name.is_some()) else { return p };
    if p.extension().map(|e| e.to_string_lossy().eq_ignore_ascii_case(ext)).unwrap_or(false) {
        return p;
    }
    let mut name = p.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{ext}"));
    p.with_file_name(name)
}
