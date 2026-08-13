use zed_extension_api::{self as zed, Os, Result};

struct GemtextExtension;

const THIS_LANGUAGE_SERVER: &'static str = "gemcap-language-server";
const THIS_REPOSITORY_OWNER: &'static str = "trislu";

impl zed::Extension for GemtextExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let server_path = find_server_path(language_server_id, worktree)?;
        Ok(zed::Command {
            command: server_path,
            args: vec![],
            env: worktree.shell_env(),
        })
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let settings =
            zed::settings::LspSettings::for_worktree(&language_server_id.to_string(), worktree)?;

        // Forward the language server settings (capsule_address, etc.) to the server
        // so it receives them via workspace/configuration
        if let Some(settings) = settings.settings {
            return Ok(Some(settings));
        }

        Ok(None)
    }
}

fn find_server_path(
    language_server_id: &zed::LanguageServerId,
    worktree: &zed::Worktree,
) -> Result<String> {
    // 1. Read binary path from Zed lsp setting, as user might choose a different server
    if let Ok(settings) =
        zed::settings::LspSettings::for_worktree(&language_server_id.to_string(), worktree)
        && let Some(binary) = settings.binary
        && let Some(path) = binary.path
    {
        let path = path.trim().to_string();
        if !path.is_empty() && std::path::Path::new(&path).exists() {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            return Ok(path);
        }
    }

    // 2. If the language server is not customized, attempt to find this one in $PATH
    if let Some(path) = worktree.which(THIS_LANGUAGE_SERVER) {
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::Downloading,
        );
        return Ok(path);
    }

    // 3. Try to download a prebuilt binary from GitHub releases
    zed::set_language_server_installation_status(
        language_server_id,
        &zed::LanguageServerInstallationStatus::CheckingForUpdate,
    );

    let (os, _arch) = zed::current_platform();
    let binary_name = format!(
        "{THIS_LANGUAGE_SERVER}-{}",
        match os {
            Os::Mac => "darwin",
            Os::Linux => "linux",
            Os::Windows => "win32.exe",
        }
    );

    let release = zed::latest_github_release(
        "{THIS_REPOSITORY_OWNER}/{THIS_LANGUAGE_SERVER}",
        zed::GithubReleaseOptions {
            require_assets: true,
            pre_release: false,
        },
    )
    .map_err(|e| format!("no GitHub release found: {e}"))?;

    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == binary_name)
        .ok_or_else(|| format!("no release asset found for {binary_name}"))?;

    zed::set_language_server_installation_status(
        language_server_id,
        &zed::LanguageServerInstallationStatus::Downloading,
    );

    zed::download_file(
        &asset.download_url,
        &binary_name,
        zed::DownloadedFileType::Uncompressed,
    )
    .map_err(|e| format!("failed to download language server: {e}"))?;

    zed::make_file_executable(&binary_name).ok();

    Ok(binary_name)
}

zed::register_extension!(GemtextExtension);
