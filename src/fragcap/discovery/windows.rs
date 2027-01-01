use super::{
    credential, observe_process, parse, valid_generation, Descriptor, Status, Target, INVALID,
};
use crate::bounded_file::{is_link_like, open_bounded_stable};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Component, Path, PathBuf, Prefix};
use windows_sys::Win32::Foundation::{
    GetLastError, ERROR_NO_MORE_FILES, ERROR_SHARING_VIOLATION, FILETIME, HANDLE,
    INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Storage::FileSystem::{
    FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification,
    GetDriveTypeW, GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_NOTIFY_CHANGE_DIR_NAME,
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_READ_ATTRIBUTES,
    FILE_SHARE_READ, FILE_SHARE_WRITE, READ_CONTROL,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, QueryFullProcessImageNameW, WaitForSingleObject,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
};

mod owner;
#[cfg(test)]
mod tests;

const UNTRUSTED: Status = Status::Unavailable("Cannot verify the local Fragcap owner");
const TOKEN: Status = Status::Unavailable("Fragcap credential unavailable");

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

struct Watch(HANDLE);

// SAFETY: this handle has no thread affinity. One worker owns it and it is
// closed only after the final synchronous poll.
unsafe impl Send for Watch {}

impl Watch {
    fn open(directory: &Path) -> Option<Self> {
        let flags = FILE_NOTIFY_CHANGE_FILE_NAME
            | FILE_NOTIFY_CHANGE_DIR_NAME
            | FILE_NOTIFY_CHANGE_LAST_WRITE;
        // SAFETY: the path is NUL-terminated for this call. Timeouts cover
        // missing directories, unsupported notifications and missed changes.
        let handle = unsafe { FindFirstChangeNotificationW(wide(directory).as_ptr(), 0, flags) };
        (handle != INVALID_HANDLE_VALUE).then_some(handle).map(Self)
    }

    fn changed(&self) -> bool {
        // SAFETY: the watcher owns the open handle throughout this poll. A
        // failed wait also requests reconciliation and a replacement watcher.
        unsafe {
            match WaitForSingleObject(self.0, 0) {
                WAIT_TIMEOUT => false,
                WAIT_OBJECT_0 => {
                    FindNextChangeNotification(self.0);
                    true
                }
                _ => true,
            }
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        // SAFETY: the notification handle is uniquely owned by this watcher.
        unsafe { FindCloseChangeNotification(self.0) };
    }
}

// Reject network roots, traversal and redirected ancestors before following
// anything in a storage override. Keep the plain directories open while reading.
fn directories(path: &Path, mut on_open: impl FnMut(&Path)) -> Result<Vec<File>, Status> {
    let mut parts = path.components();
    if !matches!(parts.next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
        || parts.next() != Some(Component::RootDir)
        || !parts.all(
            |p| matches!(p, Component::Normal(name) if !name.as_encoded_bytes().contains(&b':')),
        )
    {
        return Err(UNTRUSTED);
    }
    let mut chain: Vec<_> = path.ancestors().collect();
    let root = chain.pop().ok_or(UNTRUSTED)?;
    // SAFETY: a NUL-terminated drive root. Only removable, fixed and RAM
    // disks are local. In particular a mapped network drive is not local.
    if !matches!(unsafe { GetDriveTypeW(wide(root).as_ptr()) }, 2 | 3 | 6) {
        return Err(UNTRUSTED);
    }
    chain
        .into_iter()
        .rev()
        .map(|p| {
            let file = OpenOptions::new()
                .access_mode(FILE_READ_ATTRIBUTES | if p == path { READ_CONTROL } else { 0 })
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
                .open(p)
                .map_err(|e| {
                    if e.kind() == io::ErrorKind::NotFound {
                        Status::Waiting
                    } else {
                        UNTRUSTED
                    }
                })?;
            let meta = file.metadata().map_err(|_| UNTRUSTED)?;
            if !meta.is_dir() || is_link_like(&meta) {
                return Err(UNTRUSTED);
            }
            on_open(p);
            Ok(file)
        })
        .collect()
}

fn plain(file: &File) -> Result<BY_HANDLE_FILE_INFORMATION, Status> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    let meta = file.metadata().map_err(|_| UNTRUSTED)?;
    // SAFETY: file owns the queried handle. info has the exact output type.
    if !meta.is_file()
        || is_link_like(&meta)
        || unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0
        || info.nNumberOfLinks != 1
    {
        return Err(UNTRUSTED);
    }
    Ok(info)
}

fn held(lock: &Path) -> Result<bool, Status> {
    // Attribute-only access can inspect the live supervisor's zero-share file.
    let mut options = OpenOptions::new();
    options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    let metadata = options
        .access_mode(FILE_READ_ATTRIBUTES)
        .open(lock)
        .map_err(|_| UNTRUSTED)?;
    let info = plain(&metadata)?;
    if info.nFileSizeHigh != 0 || info.nFileSizeLow != 0 {
        return Err(UNTRUSTED);
    }
    match OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(lock)
    {
        Ok(_) => Ok(false),
        Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION as i32) => Ok(true),
        Err(_) => Err(UNTRUSTED),
    }
}

fn read(path: &Path, limit: u64) -> Result<Vec<u8>, Status> {
    let directory = fs::canonicalize(path.parent().ok_or(INVALID)?).map_err(|_| INVALID)?;
    let open = || open_bounded_stable(&directory, path, limit).map_err(|_| INVALID);
    let file = open()?;
    let before = plain(&file)?;
    let mut bytes = Vec::new();
    (&file)
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| INVALID)?;
    let after = plain(&open()?)?;
    if bytes.len() as u64 > limit
        || before.nFileSizeLow as usize != bytes.len()
        || before.nFileSizeLow != after.nFileSizeLow
        || before.dwVolumeSerialNumber != after.dwVolumeSerialNumber
        || before.nFileIndexLow != after.nFileIndexLow
        || before.nFileIndexHigh != after.nFileIndexHigh
        || before.ftLastWriteTime.dwLowDateTime != after.ftLastWriteTime.dwLowDateTime
        || before.ftLastWriteTime.dwHighDateTime != after.ftLastWriteTime.dwHighDateTime
    {
        return Err(INVALID);
    }
    Ok(bytes)
}

pub(in crate::fragcap) struct Discovery {
    plugin: Option<PathBuf>,
    watch: Option<Watch>,
}

impl Discovery {
    pub(in crate::fragcap) fn new() -> Self {
        let root = std::env::var_os("FRAGCAP_STORAGE_ROOT")
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|p| p.join(".fragcap")));
        Self::at(root.map(|p| p.join("local").join("plugins").join("eso.private")))
    }

    fn at(plugin: Option<PathBuf>) -> Self {
        let watch = plugin.as_deref().and_then(Path::parent).and_then(|parent| {
            let _guard = directories(parent, |_| {}).ok()?;
            Watch::open(parent)
        });
        Self { plugin, watch }
    }

    pub(in crate::fragcap) fn changed(&mut self) -> bool {
        self.watch.as_ref().is_some_and(Watch::changed)
    }

    pub(in crate::fragcap) fn scan(&mut self) -> Result<Descriptor, Status> {
        let plugin = self.plugin.as_deref().ok_or(UNTRUSTED)?;
        let parent = plugin.parent().ok_or(UNTRUSTED)?;
        let directory = plugin.join("discovery");
        // Watch plugins before checking for ESO, then ESO before checking for
        // discovery. If a child does not exist, keep its parent's watch active.
        // None of these nonrecursive watches receives writes to runs.
        self.watch = None;
        let pinned = directories(&directory, |path| {
            if path.starts_with(parent) {
                self.watch = Watch::open(path);
            }
        })?;
        owner::verify(pinned.last().ok_or(UNTRUSTED)?).ok_or(UNTRUSTED)?;
        let mut selected = None;
        for (index, entry) in fs::read_dir(directory).map_err(|_| UNTRUSTED)?.enumerate() {
            if index >= 64 {
                return Err(INVALID);
            }
            let path = entry.map_err(|_| INVALID)?.path();
            let Some(id) = path
                .file_name()
                .and_then(|s| s.to_str())
                .and_then(|name| name.strip_suffix(".json"))
                .filter(|id| valid_generation(id))
            else {
                continue;
            };
            if !held(&path.with_extension("lock"))? {
                continue;
            }
            if selected.is_some() {
                return Err(Status::Unavailable("Multiple active Fragcap runs"));
            }
            selected = Some(parse(&read(&path, 4096)?, id)?);
        }
        selected.ok_or(Status::Waiting)
    }

    pub(in crate::fragcap) fn token_for(
        &mut self,
        expected: &Descriptor,
    ) -> Result<String, Status> {
        if self.scan()? != *expected {
            return Err(Status::Waiting);
        }
        let runs = self.plugin.as_deref().ok_or(TOKEN)?.join("runs");
        let _guard = directories(&runs, |_| {}).map_err(|_| TOKEN)?;
        let token =
            credential(&read(&runs.join("access.token"), 256).map_err(|_| TOKEN)?).ok_or(TOKEN)?;
        if self.scan()? != *expected {
            return Err(Status::Waiting);
        }
        Ok(token)
    }
}

pub(in crate::fragcap) fn current_target() -> Option<Target> {
    // SAFETY: the snapshot and process are owned exactly once on success.
    // Every out-parameter below is valid for its call. We request only process
    // identity and liveness, never access to process memory.
    unsafe {
        let raw = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if raw == INVALID_HANDLE_VALUE {
            return None;
        }
        let snapshot = OwnedHandle::from_raw_handle(raw);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = None;
        let mut ok = Process32FirstW(snapshot.as_raw_handle(), &mut entry);
        while ok != 0 {
            observe_process(&mut found, &entry.szExeFile, entry.th32ProcessID)?;
            ok = Process32NextW(snapshot.as_raw_handle(), &mut entry);
        }
        if GetLastError() != ERROR_NO_MORE_FILES {
            return None;
        }
        let pid = found?;
        let raw = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            0,
            pid,
        );
        if raw.is_null() {
            return None;
        }
        let process = OwnedHandle::from_raw_handle(raw);
        let handle = process.as_raw_handle();
        let mut name = vec![0; 32768];
        let mut length = name.len() as u32;
        if QueryFullProcessImageNameW(handle, 0, name.as_mut_ptr(), &mut length) == 0 {
            return None;
        }
        let basename = name[..length as usize]
            .rsplit(|c| *c == b'\\' as u16)
            .next()?;
        let mut checked = None;
        observe_process(&mut checked, basename, pid)?;
        let [mut created, mut exit, mut kernel, mut user] = [FILETIME::default(); 4];
        if checked != found
            || GetProcessTimes(handle, &mut created, &mut exit, &mut kernel, &mut user) == 0
            || WaitForSingleObject(handle, 0) != WAIT_TIMEOUT
        {
            return None;
        }
        let creation_time_100ns =
            (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
        (creation_time_100ns != 0).then_some(Target {
            pid,
            creation_time_100ns,
        })
    }
}
