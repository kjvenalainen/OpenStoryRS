use std::env;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_BYTES: u64 = 1024 * 1024;
const ROTATED_LOG_COUNT: usize = 2;

static LOG_PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
static LOG_LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn initialize() {
    if let Some(path) = log_path() {
        let _guard = LOG_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !write_file_record(
            &path,
            &format!("OpenStoryRS {} started", env!("CARGO_PKG_VERSION")),
        ) {
            write_console(
                &format!(
                    "OpenStoryRS: could not write log file at {}",
                    path.display()
                ),
                true,
            );
        }
    }
}

pub(crate) fn write_line(args: fmt::Arguments<'_>, to_stderr: bool) {
    let message = args.to_string();
    let file_written = if let Some(path) = log_path() {
        let _guard = LOG_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        write_file_record(&path, &message)
    } else {
        false
    };

    if cfg!(debug_assertions) || env::var_os("OPENSTORY_LOG_CONSOLE").is_some() || !file_written {
        write_console(&message, to_stderr);
    }
}

fn write_console(message: &str, to_stderr: bool) {
    if to_stderr {
        let _ = writeln!(io::stderr().lock(), "{message}");
    } else {
        let _ = writeln!(io::stdout().lock(), "{message}");
    }
}

fn log_path() -> Option<PathBuf> {
    LOG_PATH.get_or_init(resolve_log_path).clone()
}

fn resolve_log_path() -> Option<PathBuf> {
    if let Some(path) =
        env::var_os("OPENSTORY_LOG_FILE").or_else(|| env::var_os("OPENSTORY_DEBUG_LOG"))
    {
        return Some(PathBuf::from(path));
    }

    if cfg!(debug_assertions) {
        return None;
    }

    #[cfg(target_arch = "wasm32")]
    return None;

    #[cfg(target_os = "macos")]
    {
        return Some(
            env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(env::temp_dir)
                .join("Library/Logs/OpenStoryRS/OpenStoryRS.log"),
        );
    }

    #[cfg(target_os = "windows")]
    {
        return Some(
            env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(env::temp_dir)
                .join("OpenStoryRS/Logs/OpenStoryRS.log"),
        );
    }

    #[cfg(target_os = "linux")]
    {
        return env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
            .map(|state| state.join("openstoryrs/logs/OpenStoryRS.log"));
    }

    #[allow(unreachable_code)]
    Some(env::temp_dir().join("OpenStoryRS/Logs/OpenStoryRS.log"))
}

fn write_file_record(path: &Path, message: &str) -> bool {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        if fs::create_dir_all(parent).is_err() {
            return false;
        }
    }

    rotate_if_needed(path, message.len() as u64 + 32);
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return false;
    };
    writeln!(file, "[{}] {message}", timestamp()).is_ok()
}

fn rotate_if_needed(path: &Path, incoming_bytes: u64) {
    let oversized = fs::metadata(path)
        .map(|metadata| metadata.len().saturating_add(incoming_bytes) > MAX_LOG_BYTES)
        .unwrap_or(false);
    if !oversized {
        return;
    }

    let rotated_path = |index: usize| {
        let mut name = path.as_os_str().to_owned();
        name.push(format!(".{index}"));
        PathBuf::from(name)
    };

    let oldest = rotated_path(ROTATED_LOG_COUNT);
    let _ = fs::remove_file(oldest);
    for index in (1..=ROTATED_LOG_COUNT).rev() {
        let source = if index == 1 {
            path.to_owned()
        } else {
            rotated_path(index - 1)
        };
        let destination = rotated_path(index);
        let _ = fs::remove_file(&destination);
        let _ = fs::rename(source, destination);
    }
}

fn timestamp() -> String {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}.{:03}Z", elapsed.as_secs(), elapsed.subsec_millis())
}

macro_rules! eprintln {
    ($($arg:tt)*) => {
        $crate::logging::write_line(format_args!($($arg)*), true)
    };
}

macro_rules! println {
    ($($arg:tt)*) => {
        $crate::logging::write_line(format_args!($($arg)*), false)
    };
}
