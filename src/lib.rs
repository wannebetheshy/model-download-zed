use std::fs;
use zed_extension_api::{self as zed, LanguageServerId, Result};

struct ModelDownload;

const MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin";
const MODEL_DIR: &str = "models";
const MODEL_FILE: &str = "models/ggml-tiny.bin";

impl zed::Extension for ModelDownload {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        if fs::metadata(MODEL_FILE).is_ok_and(|m| m.is_file()) {
            println!("[model-download] model already exists at {MODEL_FILE}, skipping download");
        } else {
            println!("[model-download] starting download of whisper tiny model...");

            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            zed::download_file(MODEL_URL, MODEL_DIR, zed::DownloadedFileType::Uncompressed)
                .map_err(|e| format!("failed to download model: {e}"))?;

            println!("[model-download] download complete → {MODEL_FILE}");

            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::None,
            );
        }

        let sh = worktree
            .which("sh")
            .ok_or("sh not found in PATH")?;

        Ok(zed::Command {
            command: sh,
            args: vec!["-c".into(), "sleep infinity".into()],
            env: Default::default(),
        })
    }
}

zed::register_extension!(ModelDownload);
