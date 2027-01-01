//! Filesystem paths, directory listing and file operations.

use libc::{c_char, c_void};
use std::error;
use std::ffi::{CStr, CString, NulError};
use std::fmt;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::ptr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sys::filesystem::SDL_PathInfo;

use crate::common::sdl_enum;
use crate::get_error;
use crate::sys;
use crate::Error;

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum FileSystemError {
    InvalidPathError(PathBuf),
    NulError(NulError),
    SdlError(Error),
}

impl fmt::Display for FileSystemError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use self::FileSystemError::*;

        match *self {
            InvalidPathError(ref path) => write!(f, "Invalid path: {}", path.display()),
            NulError(ref e) => write!(f, "Nul: {e}"),
            SdlError(ref e) => write!(f, "SDL error: {e}"),
        }
    }
}

impl error::Error for FileSystemError {
    fn description(&self) -> &str {
        use self::FileSystemError::*;

        match *self {
            InvalidPathError(_) => "invalid path",
            NulError(_) => "nul",
            SdlError(ref e) => &e.0,
        }
    }
}

/// Turn a AsRef<Path> into a CString so it can be passed to C
macro_rules! path_cstring {
    ($pathref:ident) => {
        let Some($pathref) = $pathref.as_ref().to_str() else {
            return Err(FileSystemError::InvalidPathError(
                $pathref.as_ref().to_owned(),
            ));
        };

        let Ok($pathref) = CString::new($pathref) else {
            return Err(FileSystemError::InvalidPathError(PathBuf::from($pathref)));
        };
    };
}

// Turn a CString into a Path for ease of use
macro_rules! cstring_path {
    ($path:ident, $error:expr) => {
        let Ok($path) = CStr::from_ptr($path).to_str() else {
            $error
        };
        let $path = Path::new($path);
    };
}

#[doc(alias = "SDL_CopyFile")]
pub fn copy_file(
    old_path: impl AsRef<Path>,
    new_path: impl AsRef<Path>,
) -> Result<(), FileSystemError> {
    path_cstring!(old_path);
    path_cstring!(new_path);
    unsafe {
        if !sys::filesystem::SDL_CopyFile(old_path.as_ptr(), new_path.as_ptr()) {
            return Err(FileSystemError::SdlError(get_error()));
        }
    }
    Ok(())
}

#[doc(alias = "SDL_CreateDirectory")]
pub fn create_directory(path: impl AsRef<Path>) -> Result<(), FileSystemError> {
    path_cstring!(path);
    unsafe {
        if !sys::filesystem::SDL_CreateDirectory(path.as_ptr()) {
            return Err(FileSystemError::SdlError(get_error()));
        }
    }
    Ok(())
}

sdl_enum! {
    /// What an [`enumerate_directory`] callback wants to happen next.
    #[doc(alias = "SDL_EnumerationResult")]
    pub enum EnumerationResult: sys::filesystem::SDL_EnumerationResult {
        /// Continue with the next entry.
        #[default]
        Continue = CONTINUE,
        /// Stop, and report success.
        Success = SUCCESS,
        /// Stop, and report failure.
        Failure = FAILURE,
    }
}

struct EnumerateState<F> {
    callback: F,
    panic: Option<Box<dyn std::any::Any + Send + 'static>>,
}

unsafe extern "C" fn c_enumerate_directory<F>(
    userdata: *mut c_void,
    dirname: *const c_char,
    fname: *const c_char,
) -> sys::filesystem::SDL_EnumerationResult
where
    F: FnMut(&Path, &Path) -> EnumerationResult,
{
    let state = &mut *(userdata as *mut EnumerateState<F>);
    if state.panic.is_some() {
        return sys::filesystem::SDL_EnumerationResult::FAILURE;
    }

    cstring_path!(
        dirname,
        return sys::filesystem::SDL_EnumerationResult::FAILURE
    );
    cstring_path!(
        fname,
        return sys::filesystem::SDL_EnumerationResult::FAILURE
    );

    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        (state.callback)(dirname, fname)
    })) {
        Ok(r) => r.into(),
        Err(p) => {
            state.panic = Some(p);
            sys::filesystem::SDL_EnumerationResult::FAILURE
        }
    }
}

/// Enumerate the entries in a directory, invoking `callback` for each one.
///
/// Runs synchronously, so `callback` may borrow caller state mutably.
#[doc(alias = "SDL_EnumerateDirectory")]
pub fn enumerate_directory<F>(path: impl AsRef<Path>, callback: F) -> Result<(), FileSystemError>
where
    F: FnMut(&Path, &Path) -> EnumerationResult,
{
    path_cstring!(path);
    let mut state = EnumerateState {
        callback,
        panic: None,
    };
    let ok = unsafe {
        sys::filesystem::SDL_EnumerateDirectory(
            path.as_ptr(),
            Some(c_enumerate_directory::<F>),
            &mut state as *mut EnumerateState<F> as *mut c_void,
        )
    };
    if let Some(p) = state.panic {
        std::panic::resume_unwind(p);
    }
    if !ok {
        return Err(FileSystemError::SdlError(get_error()));
    }
    Ok(())
}

#[doc(alias = "SDL_GetBasePath")]
pub fn get_base_path() -> Result<&'static Path, FileSystemError> {
    unsafe {
        let path = sys::filesystem::SDL_GetBasePath();
        if path.is_null() {
            return Err(FileSystemError::SdlError(get_error()));
        }
        cstring_path!(path, return Err(FileSystemError::SdlError(get_error())));
        Ok(path)
    }
}

#[doc(alias = "SDL_GetCurrentDirectory")]
pub fn get_current_directory() -> Result<PathBuf, FileSystemError> {
    unsafe {
        let path_ptr = sys::filesystem::SDL_GetCurrentDirectory();
        if path_ptr.is_null() {
            return Err(FileSystemError::SdlError(get_error()));
        }

        let path = match CStr::from_ptr(path_ptr).to_str() {
            Ok(path) => PathBuf::from(path),
            Err(_) => {
                sys::stdinc::SDL_free(path_ptr as *mut c_void);
                return Err(FileSystemError::SdlError(get_error()));
            }
        };

        sys::stdinc::SDL_free(path_ptr as *mut c_void);
        Ok(path)
    }
}

sdl_enum! {
    /// The kind of thing a path points to.
    #[doc(alias = "SDL_PathType")]
    #[non_exhaustive]
    pub enum PathType: sys::filesystem::SDL_PathType {
        /// Nothing exists at the path.
        #[default]
        None = NONE,
        /// A normal file.
        File = FILE,
        /// A directory.
        Directory = DIRECTORY,
        /// Something else, such as a device node. Symlinks are followed.
        Other = OTHER,
    }
}

impl From<sys::filesystem::SDL_PathType> for PathType {
    fn from(path_type: sys::filesystem::SDL_PathType) -> Self {
        match path_type {
            sys::filesystem::SDL_PathType::NONE => PathType::None,
            sys::filesystem::SDL_PathType::FILE => PathType::File,
            sys::filesystem::SDL_PathType::DIRECTORY => PathType::Directory,
            _ => PathType::Other,
        }
    }
}

/// Information about a filesystem path, returned by [`get_path_info`].
pub struct PathInfo {
    internal: SDL_PathInfo,
}

/// Converts an `SDL_Time` (nanoseconds since the Unix epoch, possibly negative)
/// to a `SystemTime`.
fn sdl_time_to_system_time(ns: sys::stdinc::SDL_Time) -> SystemTime {
    let offset = Duration::from_nanos(ns.unsigned_abs());
    if ns >= 0 {
        UNIX_EPOCH + offset
    } else {
        UNIX_EPOCH - offset
    }
}

impl PathInfo {
    /// Whether the path is a file, a directory, or something else.
    pub fn path_type(&self) -> PathType {
        self.internal.r#type.into()
    }

    /// Size in bytes.
    pub fn size(&self) -> u64 {
        self.internal.size
    }

    /// When the path was created.
    pub fn create_time(&self) -> SystemTime {
        sdl_time_to_system_time(self.internal.create_time)
    }

    /// When the path was last modified.
    pub fn modify_time(&self) -> SystemTime {
        sdl_time_to_system_time(self.internal.modify_time)
    }

    /// When the path was last read.
    pub fn access_time(&self) -> SystemTime {
        sdl_time_to_system_time(self.internal.access_time)
    }
}

impl fmt::Debug for PathInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PathInfo")
            .field("path_type", &self.path_type())
            .field("size", &self.size())
            .field("create_time", &self.create_time())
            .field("modify_time", &self.modify_time())
            .field("access_time", &self.access_time())
            .finish()
    }
}

#[doc(alias = "SDL_GetPathInfo")]
pub fn get_path_info(path: impl AsRef<Path>) -> Result<PathInfo, FileSystemError> {
    let mut info = SDL_PathInfo {
        r#type: sys::filesystem::SDL_PathType::NONE,
        size: 0,
        create_time: 0,
        modify_time: 0,
        access_time: 0,
    };
    path_cstring!(path);

    unsafe {
        if !sys::filesystem::SDL_GetPathInfo(path.as_ptr(), &mut info as *mut SDL_PathInfo) {
            return Err(FileSystemError::SdlError(get_error()));
        }
    }

    Ok(PathInfo { internal: info })
}

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum PrefPathError {
    InvalidOrganizationName(NulError),
    InvalidApplicationName(NulError),
    SdlError(Error),
}

impl fmt::Display for PrefPathError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use self::PrefPathError::*;

        match *self {
            InvalidOrganizationName(ref e) => write!(f, "Invalid organization name: {e}"),
            InvalidApplicationName(ref e) => write!(f, "Invalid application name: {e}"),
            SdlError(ref e) => write!(f, "SDL error: {e}"),
        }
    }
}

impl error::Error for PrefPathError {
    fn description(&self) -> &str {
        use self::PrefPathError::*;

        match *self {
            InvalidOrganizationName(_) => "invalid organization name",
            InvalidApplicationName(_) => "invalid application name",
            SdlError(ref e) => &e.0,
        }
    }
}

/// Return the preferred directory for the application to write files on this
/// system, based on the given organization and application name.
#[doc(alias = "SDL_GetPrefPath")]
pub fn get_pref_path(org_name: &str, app_name: &str) -> Result<PathBuf, PrefPathError> {
    let org = match CString::new(org_name) {
        Ok(s) => s,
        Err(err) => return Err(PrefPathError::InvalidOrganizationName(err)),
    };
    let app = match CString::new(app_name) {
        Ok(s) => s,
        Err(err) => return Err(PrefPathError::InvalidApplicationName(err)),
    };

    let path = unsafe {
        let buf = sys::filesystem::SDL_GetPrefPath(
            org.as_ptr() as *const c_char,
            app.as_ptr() as *const c_char,
        );
        if buf.is_null() {
            return Err(PrefPathError::SdlError(get_error()));
        }
        let path = CStr::from_ptr(buf).to_str().map(PathBuf::from);
        sys::stdinc::SDL_free(buf as *mut c_void);
        path
    };

    path.map_err(|_| PrefPathError::SdlError(Error("pref path is not valid UTF-8".to_owned())))
}

sdl_enum! {
    /// A well-known folder of the current user, for [`get_user_folder`].
    ///
    /// Not every system has all of them.
    #[doc(alias = "SDL_Folder")]
    #[non_exhaustive]
    pub enum Folder: sys::filesystem::SDL_Folder {
        /// The home folder, which usually contains most of the others.
        #[default]
        Home = HOME,
        /// Files shown on the desktop.
        Desktop = DESKTOP,
        /// Documents. A good place to save a user's projects.
        Documents = DOCUMENTS,
        /// Files downloaded from the internet.
        Downloads = DOWNLOADS,
        /// Music files.
        Music = MUSIC,
        /// Image files.
        Pictures = PICTURES,
        /// Files shared with other users of the same computer.
        PublicShare = PUBLICSHARE,
        /// Save files for games.
        SavedGames = SAVEDGAMES,
        /// Screenshots.
        Screenshots = SCREENSHOTS,
        /// Templates for new files.
        Templates = TEMPLATES,
        /// Video files.
        Videos = VIDEOS,
    }
}

#[doc(alias = "SDL_GetUserFolder")]
pub fn get_user_folder(folder: Folder) -> Result<&'static Path, FileSystemError> {
    unsafe {
        let path = sys::filesystem::SDL_GetUserFolder(folder.into());
        cstring_path!(path, return Err(FileSystemError::SdlError(get_error())));
        Ok(path)
    }
}

bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct GlobFlags: u32 {
        const NONE = 0;
        const CASEINSENSITIVE = sys::filesystem::SDL_GLOB_CASEINSENSITIVE.0;
    }
}

impl From<GlobFlags> for sys::filesystem::SDL_GlobFlags {
    fn from(flags: GlobFlags) -> Self {
        sys::filesystem::SDL_GlobFlags(flags.bits() as sys::stdinc::Uint32)
    }
}

impl From<sys::filesystem::SDL_GlobFlags> for GlobFlags {
    fn from(flags: sys::filesystem::SDL_GlobFlags) -> Self {
        GlobFlags::from_bits_truncate(flags.0)
    }
}

pub struct GlobResultsIter<'a> {
    results: &'a GlobResults<'a>,
    index: isize,
}

impl<'a> Iterator for GlobResultsIter<'a> {
    type Item = &'a Path;
    fn next(&mut self) -> Option<Self::Item> {
        let current = self.results.get(self.index);
        self.index += 1;
        current
    }
}

pub struct GlobResults<'a> {
    internal: *mut *mut c_char,
    count: isize,
    phantom: PhantomData<&'a *mut *mut c_char>,
}

impl GlobResults<'_> {
    fn new(internal: *mut *mut c_char, count: isize) -> Self {
        Self {
            internal,
            count,
            phantom: PhantomData,
        }
    }

    fn get<I>(&self, index: I) -> Option<&Path>
    where
        I: Into<isize>,
    {
        let index = index.into();
        if index >= self.count {
            return None;
        }
        unsafe {
            let path = *self.internal.offset(index);
            cstring_path!(path, return None);
            Some(path)
        }
    }
}

impl<'a> IntoIterator for &'a GlobResults<'a> {
    type Item = &'a Path;
    type IntoIter = GlobResultsIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        Self::IntoIter {
            results: self,
            index: 0,
        }
    }
}

impl Drop for GlobResults<'_> {
    fn drop(&mut self) {
        unsafe {
            sys::stdinc::SDL_free(self.internal as *mut c_void);
        }
    }
}

#[doc(alias = "SDL_GlobDirectory")]
pub fn glob_directory(
    path: impl AsRef<Path>,
    pattern: Option<&str>,
    flags: GlobFlags,
) -> Result<GlobResults<'_>, FileSystemError> {
    path_cstring!(path);
    let pattern = match pattern {
        Some(pattern) => match CString::new(pattern) {
            Ok(pattern) => Some(pattern),
            Err(error) => return Err(FileSystemError::NulError(error)),
        },
        None => None,
    };
    let pattern_ptr = pattern.as_ref().map_or(ptr::null(), |pat| pat.as_ptr());
    let mut count = 0;

    let results = unsafe {
        let sys_flags: sys::filesystem::SDL_GlobFlags = flags.into();
        let paths = sys::filesystem::SDL_GlobDirectory(
            path.as_ptr(),
            pattern_ptr,
            sys_flags,
            &mut count as *mut i32,
        );
        if paths.is_null() {
            return Err(FileSystemError::SdlError(get_error()));
        }
        GlobResults::new(paths, count as isize)
    };
    Ok(results)
}

#[doc(alias = "SDL_RemovePath")]
pub fn remove_path(path: impl AsRef<Path>) -> Result<(), FileSystemError> {
    path_cstring!(path);
    unsafe {
        if !sys::filesystem::SDL_RemovePath(path.as_ptr()) {
            return Err(FileSystemError::SdlError(get_error()));
        }
    }
    Ok(())
}

#[doc(alias = "SDL_RenamePath")]
pub fn rename_path(
    old_path: impl AsRef<Path>,
    new_path: impl AsRef<Path>,
) -> Result<(), FileSystemError> {
    path_cstring!(old_path);
    path_cstring!(new_path);

    unsafe {
        if !sys::filesystem::SDL_RenamePath(old_path.as_ptr(), new_path.as_ptr()) {
            return Err(FileSystemError::SdlError(get_error()));
        }
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use super::{
        enumerate_directory, get_path_info, sdl_time_to_system_time, EnumerationResult,
        FileSystemError, PathType,
    };
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{Duration, UNIX_EPOCH};

    /// RAII tempdir: auto-removes on drop so failed assertions don't leak.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "sdl3-rs-enumerate-{}-{}-{}",
                label,
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed),
            ));
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn enumerate_directory_captures_state() {
        let dir = TempDir::new("collect");
        fs::write(dir.path().join("a.txt"), b"").unwrap();
        fs::write(dir.path().join("b.txt"), b"").unwrap();

        let mut names = Vec::new();
        enumerate_directory(dir.path(), |_d, f| {
            names.push(f.to_string_lossy().into_owned());
            EnumerationResult::Continue
        })
        .unwrap();

        names.sort();
        assert_eq!(names, vec!["a.txt", "b.txt"]);
    }

    #[test]
    fn enumerate_directory_early_stop() {
        let dir = TempDir::new("stop");
        fs::write(dir.path().join("a.txt"), b"").unwrap();
        fs::write(dir.path().join("b.txt"), b"").unwrap();
        fs::write(dir.path().join("c.txt"), b"").unwrap();

        let mut calls = 0u32;
        enumerate_directory(dir.path(), |_d, _f| {
            calls += 1;
            EnumerationResult::Success
        })
        .unwrap();

        assert_eq!(calls, 1);
    }

    /// Panics from the user callback must propagate, AND subsequent
    /// invocations of the same enumeration must be suppressed (the
    /// `state.panic.is_some()` short-circuit in c_enumerate_directory).
    #[test]
    fn enumerate_directory_propagates_panic_mid_iteration() {
        let dir = TempDir::new("panic");
        for name in ["a.txt", "b.txt", "c.txt"] {
            fs::write(dir.path().join(name), b"").unwrap();
        }

        let mut seen = Vec::new();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            enumerate_directory(dir.path(), |_d, f| {
                let name = f.to_string_lossy().into_owned();
                seen.push(name.clone());
                if name == "b.txt" {
                    panic!("boom");
                }
                EnumerationResult::Continue
            })
        }));

        let payload = result.expect_err("expected panic to propagate");
        let msg = payload
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| payload.downcast_ref::<String>().map(String::as_str));
        assert_eq!(msg, Some("boom"));

        // Ensure the panic short-circuit fired: no callback runs after b.txt.
        // Because directory order is platform-dependent, the strongest check
        // we can make is that we stopped at the panicking entry.
        assert!(seen.contains(&"b.txt".to_string()));
        assert_eq!(seen.last().unwrap(), "b.txt");
    }

    #[test]
    fn enumerate_directory_nonexistent_path() {
        let bogus = std::env::temp_dir().join("sdl3-rs-this-does-not-exist-xyz123");
        let err = enumerate_directory(&bogus, |_d, _f| EnumerationResult::Continue);
        assert!(matches!(err, Err(FileSystemError::SdlError(_))));
    }

    #[test]
    fn path_info_reports_file_type_and_size() {
        let dir = TempDir::new("path-info");
        let file = dir.path().join("data.bin");
        fs::write(&file, [0u8; 123]).unwrap();

        let info = get_path_info(&file).unwrap();
        assert_eq!(info.path_type(), PathType::File);
        assert_eq!(info.size(), 123);
        assert!(info.modify_time() > UNIX_EPOCH);

        let info = get_path_info(dir.path()).unwrap();
        assert_eq!(info.path_type(), PathType::Directory);
    }

    #[test]
    fn sdl_time_before_epoch() {
        assert_eq!(
            sdl_time_to_system_time(-1_000_000_000),
            UNIX_EPOCH - Duration::from_secs(1)
        );
        assert_eq!(sdl_time_to_system_time(0), UNIX_EPOCH);
    }
}
