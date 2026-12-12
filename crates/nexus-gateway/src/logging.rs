//! Where the gateway process writes its logs.
//!
//! By default logs are JSON lines on stdout. A Windows service has no console,
//! so under the Service Control Manager they (and the reason a service failed
//! to start) would go nowhere; setting [`LOG_FILE_ENV`] makes the gateway
//! append them to a file instead.

use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

/// Environment variable naming a file the gateway appends its logs to instead
/// of writing them to stdout.
pub const LOG_FILE_ENV: &str = "NEXUS_ZT_LOG_FILE";

/// The log file requested through [`LOG_FILE_ENV`], if any.
#[must_use]
pub fn log_file_from_env() -> Option<PathBuf> {
    parse_log_file(std::env::var_os(LOG_FILE_ENV))
}

/// An unset or blank value means "log to stdout".
fn parse_log_file(value: Option<OsString>) -> Option<PathBuf> {
    let value = value?;
    if value.to_string_lossy().trim().is_empty() {
        return None;
    }
    Some(PathBuf::from(value))
}

/// Open `path` for appending, creating the file and any missing parent
/// directories. Existing content is kept.
///
/// # Errors
///
/// Returns the underlying I/O error if a directory or the file cannot be
/// created or opened.
pub fn open_log_file(path: &Path) -> io::Result<File> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    OpenOptions::new().create(true).append(true).open(path)
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;

    #[test]
    fn an_unset_or_blank_variable_means_stdout() {
        assert_eq!(parse_log_file(None), None);
        assert_eq!(parse_log_file(Some(OsString::new())), None);
        assert_eq!(parse_log_file(Some(OsString::from("   "))), None);
    }

    #[test]
    fn a_path_is_taken_as_written() {
        assert_eq!(
            parse_log_file(Some(OsString::from("C:\\nexus\\logs\\gateway.log"))),
            Some(PathBuf::from("C:\\nexus\\logs\\gateway.log"))
        );
    }

    #[test]
    fn missing_parent_directories_are_created() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("logs").join("nested").join("gateway.log");

        let mut file = open_log_file(&path).expect("log file opens");
        writeln!(file, "first").expect("write");

        assert_eq!(std::fs::read_to_string(&path).expect("read"), "first\n");
    }

    #[test]
    fn reopening_appends_instead_of_truncating() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("gateway.log");

        writeln!(open_log_file(&path).expect("first open"), "one").expect("write");
        writeln!(open_log_file(&path).expect("second open"), "two").expect("write");

        let mut text = String::new();
        File::open(&path)
            .expect("open for reading")
            .read_to_string(&mut text)
            .expect("read");
        assert_eq!(text, "one\ntwo\n");
    }

    #[test]
    fn an_empty_path_is_an_error_not_a_panic() {
        assert!(open_log_file(Path::new("")).is_err());
    }

    #[test]
    fn a_path_below_a_regular_file_is_an_error_not_a_panic() {
        let dir = tempfile::tempdir().expect("temp dir");
        let blocker = dir.path().join("blocker");
        std::fs::write(&blocker, "not a directory").expect("write");

        assert!(open_log_file(&blocker.join("gateway.log")).is_err());
    }
}
