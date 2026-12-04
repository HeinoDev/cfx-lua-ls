use std::fs;

use zed_extension_api::settings::LspSettings;
use zed_extension_api::{
    self as zed, Architecture, DownloadedFileType, GithubReleaseOptions, LanguageServerId,
    LanguageServerInstallationStatus, Os, Result,
};

const RELEASE_REPOSITORY: &str = "TGIANN/cfx-lua-ls";

struct CfxLuaLsExtension;

fn binary_name(os: Os) -> &'static str {
    match os {
        Os::Windows => "cfx-lua-ls.exe",
        Os::Mac | Os::Linux => "cfx-lua-ls",
    }
}

fn release_triple(os: Os, arch: Architecture) -> Result<&'static str> {
    match (os, arch) {
        (Os::Windows, Architecture::X8664) => Ok("x86_64-pc-windows-msvc"),
        (Os::Linux, Architecture::X8664) => Ok("x86_64-unknown-linux-gnu"),
        (Os::Mac, Architecture::Aarch64) => Ok("aarch64-apple-darwin"),
        (Os::Mac, Architecture::X8664) => Ok("x86_64-apple-darwin"),
        _ => Err(format!("no cfx-lua-ls release for {os:?} {arch:?}")),
    }
}

fn download_server(language_server_id: &LanguageServerId, os: Os, arch: Architecture) -> Result<String> {
    let triple = release_triple(os, arch)?;
    let (extension, file_type) = match os {
        Os::Windows => ("zip", DownloadedFileType::Zip),
        Os::Mac | Os::Linux => ("tar.gz", DownloadedFileType::GzipTar),
    };

    let release = zed::latest_github_release(
        RELEASE_REPOSITORY,
        GithubReleaseOptions { require_assets: true, pre_release: false },
    )?;
    let version_dir = format!("cfx-lua-ls-{}", release.version);
    let binary_path = format!("{version_dir}/{}", binary_name(os));
    if fs::metadata(&binary_path).is_ok_and(|metadata| metadata.is_file()) {
        return Ok(binary_path);
    }

    let asset_name = format!("cfx-lua-ls-{triple}.{extension}");
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == asset_name)
        .ok_or_else(|| format!("release {} has no {asset_name}", release.version))?;

    zed::set_language_server_installation_status(language_server_id, &LanguageServerInstallationStatus::Downloading);
    zed::download_file(&asset.download_url, &version_dir, file_type)?;
    if !matches!(os, Os::Windows) {
        zed::make_file_executable(&binary_path)?;
    }
    Ok(binary_path)
}

impl zed::Extension for CfxLuaLsExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let (os, arch) = zed::current_platform();
        let command = match worktree.which(binary_name(os)) {
            Some(path) => path,
            None => download_server(language_server_id, os, arch)?,
        };

        Ok(zed::Command { command, args: vec!["lsp".to_string()], env: Vec::new() })
    }

    // `lsp.cfx-lua-ls.initialization_options` / `settings` from Zed's settings;
    // the settings reach the server as `workspace/didChangeConfiguration`.
    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        Ok(LspSettings::for_worktree(language_server_id.as_ref(), worktree).ok().and_then(|s| s.initialization_options))
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        Ok(LspSettings::for_worktree(language_server_id.as_ref(), worktree).ok().and_then(|s| s.settings))
    }
}

zed::register_extension!(CfxLuaLsExtension);
