use flate2::{bufread::GzEncoder, Compression};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, TryLockError};
use std::time::Duration;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::{content_base, current_launcher_version, install_dir, launcher_path, player_session};

const ISSUE_TRACKER: &str = "https://github.com/davidadas/rebellion2/issues";
static SUBMISSION: Mutex<()> = Mutex::new(());
static SIGN_IN: Mutex<()> = Mutex::new(());

const MAX_ATTACHMENTS_BYTES: usize = 20 * 1024 * 1024;
const MAX_REPORT_BODY_BYTES: usize = MAX_ATTACHMENTS_BYTES + 32 * 1024;
const MAX_SAVE_BYTES: u64 = 128 * 1024 * 1024;
const MAX_PLAYER_LOG_BYTES: usize = 1024 * 1024;
const GAME_PROFILE: &str = "AdasGames/Rebellion 2";
const TRUNCATED_LOG_NOTICE: &[u8] = b"[Earlier log entries omitted]\n\n";

#[derive(Deserialize, Serialize)]
pub(crate) struct Issue {
    number: u64,
}

#[derive(Deserialize)]
struct InvalidReportResponse {
    error: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ReportError {
    SignIn,
    Invalid,
    ReportLinks,
    ReportLanguage,
    InvalidAttachments,
    AttachmentsTooLarge,
    AttachmentsUnavailable,
    Busy,
    RateLimited,
    Unavailable,
    Unknown,
    SaveUnreadable,
    SaveTooLarge,
    PlayerLogUnavailable,
}

/// Exposes the report commands to the packaged launcher UI.
pub(crate) fn with_commands(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            pick_bug_report_save,
            read_bug_report_log,
            submit_bug_report,
            sign_in_for_bug_reports,
            open_bug_report,
        ])
}

/// Opens the native save picker and returns the selected file's name and gzip data.
#[tauri::command]
async fn pick_bug_report_save(window: WebviewWindow) -> Result<Response, ReportError> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut chooser = window
            .dialog()
            .file()
            .set_parent(&window)
            .set_title("Choose a Rebellion 2 save")
            .add_filter("Rebellion 2 save", &["sav"]);
        if let Some(directory) = save_directory(&window) {
            chooser = chooser.set_directory(directory);
        }
        let Some(selection) = chooser.blocking_pick_file() else {
            return Ok(Response::new(Vec::new()));
        };
        let path = selection
            .into_path()
            .map_err(|_| ReportError::SaveUnreadable)?;
        encode_save(&path).map(Response::new)
    })
    .await
    .map_err(|_| ReportError::SaveUnreadable)?
}

/// Finds the saves directory in the game's platform-specific Unity profile.
fn save_directory(window: &WebviewWindow) -> Option<PathBuf> {
    #[cfg(not(target_os = "macos"))]
    let candidates = [player_log_directory(window)?.join("saves")];
    #[cfg(target_os = "macos")]
    let candidates = {
        let home = window.path().home_dir().ok()?;
        let support = home.join("Library").join("Application Support");
        [
            support.join("unity.AdasGames.Rebellion 2").join("saves"),
            support.join(GAME_PROFILE).join("saves"),
        ]
    };
    candidates.into_iter().find(|directory| directory.is_dir())
}

/// Resolves the Unity Player.log directory for this game on the current platform.
fn player_log_directory(window: &WebviewWindow) -> Option<PathBuf> {
    let home = window.path().home_dir().ok()?;
    #[cfg(target_os = "windows")]
    let base = home.join("AppData").join("LocalLow");
    #[cfg(target_os = "macos")]
    let base = home.join("Library").join("Logs");
    #[cfg(target_os = "linux")]
    let base = window
        .path()
        .config_dir()
        .unwrap_or_else(|_| home.join(".config"))
        .join("unity3d");
    Some(base.join(GAME_PROFILE))
}

/// Reads the current game log for a report that opts in to including it.
#[tauri::command]
async fn read_bug_report_log(window: WebviewWindow) -> Result<Response, ReportError> {
    let path = player_log_directory(&window)
        .ok_or(ReportError::PlayerLogUnavailable)?
        .join("Player.log");
    tauri::async_runtime::spawn_blocking(move || read_player_log(&path).map(Response::new))
        .await
        .map_err(|_| ReportError::PlayerLogUnavailable)?
}

/// Reads the game log, retaining the most recent bytes if it exceeds the attachment limit.
fn read_player_log(path: &Path) -> Result<Vec<u8>, ReportError> {
    let mut file = File::open(path).map_err(|_| ReportError::PlayerLogUnavailable)?;
    let metadata = file
        .metadata()
        .map_err(|_| ReportError::PlayerLogUnavailable)?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(ReportError::PlayerLogUnavailable);
    }

    let mut bytes = Vec::new();
    if metadata.len() > MAX_PLAYER_LOG_BYTES as u64 {
        let tail_length = MAX_PLAYER_LOG_BYTES - TRUNCATED_LOG_NOTICE.len();
        file.seek(SeekFrom::Start(metadata.len() - tail_length as u64))
            .map_err(|_| ReportError::PlayerLogUnavailable)?;
        bytes.extend_from_slice(TRUNCATED_LOG_NOTICE);
    }

    let notice_length = bytes.len();
    file.take((MAX_PLAYER_LOG_BYTES - notice_length) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| ReportError::PlayerLogUnavailable)?;
    if bytes.len() == notice_length {
        return Err(ReportError::PlayerLogUnavailable);
    }
    Ok(bytes)
}

/// Encodes a user-selected save as a JSON filename line followed by compressed bytes.
fn encode_save(path: &Path) -> Result<Vec<u8>, ReportError> {
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| {
            name.encode_utf16().count() <= 180
                && !name.chars().any(char::is_control)
                && Path::new(name)
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("sav"))
        })
        .ok_or(ReportError::SaveUnreadable)?;
    let file = File::open(path).map_err(|_| ReportError::SaveUnreadable)?;
    let metadata = file.metadata().map_err(|_| ReportError::SaveUnreadable)?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(ReportError::SaveUnreadable);
    }
    if metadata.len() > MAX_SAVE_BYTES {
        return Err(ReportError::SaveTooLarge);
    }

    let mut payload = serde_json::to_vec(filename).map_err(|_| ReportError::SaveUnreadable)?;
    payload.push(b'\n');
    let prefix_bytes = payload.len();
    let mut encoder = GzEncoder::new(
        BufReader::new(file.take(MAX_SAVE_BYTES + 1)),
        Compression::fast(),
    );
    encoder
        .by_ref()
        .take((MAX_ATTACHMENTS_BYTES + 1) as u64)
        .read_to_end(&mut payload)
        .map_err(|_| ReportError::SaveUnreadable)?;
    if encoder.get_ref().get_ref().limit() == 0 {
        return Err(ReportError::SaveTooLarge);
    }
    if payload.len() - prefix_bytes > MAX_ATTACHMENTS_BYTES {
        return Err(ReportError::AttachmentsTooLarge);
    }
    Ok(payload)
}

/// Posts the selected report fields and attachments using the stored player session.
#[tauri::command]
async fn submit_bug_report(request: Request<'_>) -> Result<Issue, ReportError> {
    let InvokeBody::Raw(body) = request.body() else {
        return Err(ReportError::Invalid);
    };
    if body.len() > MAX_REPORT_BODY_BYTES {
        return Err(ReportError::AttachmentsTooLarge);
    }
    let content_type = request
        .headers()
        .get("x-report-content-type")
        .and_then(|value| value.to_str().ok())
        .filter(|value| value.starts_with("multipart/form-data; boundary=") && value.len() <= 128)
        .ok_or(ReportError::Invalid)?
        .to_owned();
    let body = body.clone();

    tauri::async_runtime::spawn_blocking(move || {
        let _in_flight = match SUBMISSION.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::WouldBlock) => return Err(ReportError::Busy),
            Err(TryLockError::Poisoned(_)) => return Err(ReportError::Unavailable),
        };
        let base = content_base().ok_or(ReportError::Unavailable)?;
        let session = install_dir()
            .ok()
            .and_then(|directory| player_session::load(&directory.join(player_session::FILE_NAME)))
            .ok_or(ReportError::SignIn)?;
        post_report(&base, &session, &content_type, &body)
    })
    .await
    .map_err(|_| ReportError::Unknown)?
}

/// Sends a single multipart request to the content worker and bounds the response.
fn post_report(
    base: &str,
    session: &str,
    content_type: &str,
    body: &[u8],
) -> Result<Issue, ReportError> {
    let endpoint = format!("{base}support/bug-reports");
    let launcher_version =
        current_launcher_version().unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned());
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(90))
        .redirects(0)
        .build();
    let response = agent
        .post(&endpoint)
        .set("Authorization", &format!("Bearer {session}"))
        .set("Content-Type", content_type)
        .set("X-Launcher-Version", &launcher_version)
        .send_bytes(body);
    match response {
        Ok(response) if response.status() == 201 => {
            let issue: Issue = serde_json::from_reader(response.into_reader().take(1024))
                .map_err(|_| ReportError::Unknown)?;
            if issue.number == 0 {
                return Err(ReportError::Unknown);
            }
            Ok(issue)
        }
        Err(ureq::Error::Status(400, response)) => {
            let reason = serde_json::from_reader::<_, InvalidReportResponse>(
                response.into_reader().take(1024),
            )
            .ok()
            .map(|response| response.error);
            Err(match reason.as_deref() {
                Some("report_links") => ReportError::ReportLinks,
                Some("report_language") => ReportError::ReportLanguage,
                _ => ReportError::Invalid,
            })
        }
        Err(ureq::Error::Status(401, _)) => Err(ReportError::SignIn),
        Err(ureq::Error::Status(413, _)) => Err(ReportError::AttachmentsTooLarge),
        Err(ureq::Error::Status(422, _)) => Err(ReportError::InvalidAttachments),
        Err(ureq::Error::Status(424, _)) => Err(ReportError::AttachmentsUnavailable),
        Err(ureq::Error::Status(429, _)) => Err(ReportError::RateLimited),
        Err(ureq::Error::Status(404 | 405 | 503, _)) => Err(ReportError::Unavailable),
        Err(ureq::Error::Transport(error))
            if matches!(
                error.kind(),
                ureq::ErrorKind::ConnectionFailed | ureq::ErrorKind::Dns
            ) =>
        {
            Err(ReportError::Unavailable)
        }
        _ => Err(ReportError::Unknown),
    }
}

/// Uses the existing player sign-in flow in a separate window, preserving the report draft.
#[tauri::command]
async fn sign_in_for_bug_reports() -> Result<bool, ()> {
    tauri::async_runtime::spawn_blocking(|| {
        let _in_flight = SIGN_IN.try_lock().map_err(|_| ())?;
        let launcher = launcher_path().map_err(|_| ())?;
        let file = install_dir()
            .map_err(|_| ())?
            .join(player_session::FILE_NAME);
        let status = std::process::Command::new(launcher)
            .arg("--auth-only")
            .arg("--session-file")
            .arg(&file)
            .status()
            .map_err(|_| ())?;
        Ok(status.success() && player_session::load(&file).is_some())
    })
    .await
    .map_err(|_| ())?
}

/// Opens a created ticket or the issue tracker in the default browser.
#[tauri::command]
async fn open_bug_report(number: Option<u64>) -> Result<(), String> {
    let url = match number {
        Some(number) if number > 0 => format!("{ISSUE_TRACKER}/{number}"),
        _ => ISSUE_TRACKER.to_owned(),
    };
    tauri::async_runtime::spawn_blocking(move || crate::open_browser(&url).map_err(|_| url))
        .await
        .map_err(|_| ISSUE_TRACKER.to_owned())?
}

#[cfg(test)]
mod tests {
    use super::{
        encode_save, read_player_log, ReportError, MAX_PLAYER_LOG_BYTES, TRUNCATED_LOG_NOTICE,
    };
    use flate2::read::GzDecoder;
    use std::io::Read;

    #[test]
    fn encode_save_preserves_the_filename_and_payload() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("Sample campaign.sav");
        let save = b"<?xml version=\"1.0\"?><Campaign />";
        std::fs::write(&path, save).unwrap();
        let encoded = encode_save(&path).ok().unwrap();
        let newline = encoded.iter().position(|byte| *byte == b'\n').unwrap();
        assert_eq!(
            serde_json::from_slice::<String>(&encoded[..newline]).unwrap(),
            "Sample campaign.sav"
        );
        let mut decoded = Vec::new();
        GzDecoder::new(&encoded[newline + 1..])
            .read_to_end(&mut decoded)
            .unwrap();
        assert_eq!(decoded, save);
    }

    #[test]
    fn read_player_log_small_log_returns_the_complete_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("Player.log");
        let log = b"Unity started\r\nGame exited\r\n";
        std::fs::write(&path, log).unwrap();
        assert_eq!(read_player_log(&path).ok().unwrap(), log);
    }

    #[test]
    fn read_player_log_large_log_retains_recent_entries_within_the_limit() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("Player.log");
        let mut log = vec![b'a'; MAX_PLAYER_LOG_BYTES];
        log.extend_from_slice(b"\nRecent game error\n");
        std::fs::write(&path, log).unwrap();
        let bytes = read_player_log(&path).ok().unwrap();
        assert_eq!(bytes.len(), MAX_PLAYER_LOG_BYTES);
        assert!(bytes.starts_with(TRUNCATED_LOG_NOTICE));
        assert!(bytes.ends_with(b"\nRecent game error\n"));
    }

    #[test]
    fn read_player_log_unavailable_file_returns_a_log_error() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("Player.log");
        assert!(matches!(
            read_player_log(&path),
            Err(ReportError::PlayerLogUnavailable)
        ));
    }
}
