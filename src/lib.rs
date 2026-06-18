mod nuget;

use std::fs;

use zed_extension_api::{self as zed, settings::LspSettings, Result};

use nuget::NuGetClient;

// --- Roslyn constants ---
const ROSLYN_PACKAGE_PREFIX: &str = "roslyn-language-server";
const ROSLYN_SERVER_BINARY: &str = "Microsoft.CodeAnalysis.LanguageServer";
const ROSLYN_ID: &str = "roslyn";

// --- csharp-ls constants ---
const CSHARP_LS_ID: &str = "csharp-ls";
const CSHARP_LS_BINARY: &str = "csharp-ls";

struct RazorExtension {
    cached_roslyn_path: Option<ServerPath>,
    nuget: NuGetClient,
}

// -------------------------------------------------------------------------
// Roslyn helpers
// -------------------------------------------------------------------------

impl RazorExtension {
    fn get_platform_rid() -> &'static str {
        match zed::current_platform() {
            (zed::Os::Windows, zed::Architecture::X8664) => "win-x64",
            (zed::Os::Windows, zed::Architecture::Aarch64) => "win-arm64",
            (zed::Os::Linux, zed::Architecture::X8664) => "linux-x64",
            (zed::Os::Linux, zed::Architecture::Aarch64) => "linux-arm64",
            (zed::Os::Mac, zed::Architecture::X8664) => "osx-x64",
            (zed::Os::Mac, zed::Architecture::Aarch64) => "osx-arm64",
            _ => "any",
        }
    }

    fn find_roslyn_path(rid: &str, version_dir: &str) -> Result<ServerPath> {
        let tools_dir = format!("{version_dir}/tools");

        let tfm = fs::read_dir(&tools_dir)
            .map_err(|e| format!("failed to read tools directory '{tools_dir}': {e}"))?
            .filter_map(|entry| {
                let entry = entry.ok()?;
                if entry.file_type().ok()?.is_dir() {
                    entry.file_name().into_string().ok()
                } else {
                    None
                }
            })
            .next()
            .ok_or_else(|| format!("no TFM directory found inside '{tools_dir}'"))?;

        let server_dir = format!("{tools_dir}/{tfm}/{rid}");
        let path = if rid == "any" {
            ServerPath::Dll(format!("{server_dir}/{ROSLYN_SERVER_BINARY}.dll"))
        } else if rid.starts_with("win-") {
            ServerPath::Exe(format!("{server_dir}/{ROSLYN_SERVER_BINARY}.exe"))
        } else {
            ServerPath::Exe(format!("{server_dir}/{ROSLYN_SERVER_BINARY}"))
        };

        match path {
            ServerPath::Dll(ref p) => Ok(ServerPath::Dll(absolute_path(p)?)),
            ServerPath::Exe(ref p) => Ok(ServerPath::Exe(absolute_path(p)?)),
        }
    }

    fn build_roslyn_command(
        server_path: &ServerPath,
        user_args: Option<Vec<String>>,
    ) -> zed::Command {
        let mut extra_args = vec!["--stdio".to_string()];
        if let Some(args) = user_args {
            extra_args.extend(args);
        }

        match server_path {
            ServerPath::Dll(path) => {
                let mut args = vec!["exec".to_string(), path.clone()];
                args.extend(extra_args);
                zed::Command {
                    command: "dotnet".to_string(),
                    args,
                    env: Default::default(),
                }
            }
            ServerPath::Exe(path) => zed::Command {
                command: path.clone(),
                args: extra_args,
                env: Default::default(),
            },
        }
    }

    fn roslyn_command(&mut self, language_server_id: &zed::LanguageServerId, worktree: &zed::Worktree) -> Result<zed::Command> {
        let binary_settings = LspSettings::for_worktree(ROSLYN_ID, worktree)
            .ok()
            .and_then(|s| s.binary);
        let binary_args = binary_settings.as_ref().and_then(|s| s.arguments.clone());

        if let Some(path) = binary_settings.and_then(|s| s.path) {
            return Ok(zed::Command {
                command: path,
                args: binary_args.unwrap_or_default(),
                env: Default::default(),
            });
        }

        // Use cached path if still valid
        if let Some(ref server_path) = self.cached_roslyn_path {
            if fs::metadata(server_path.as_str()).is_ok_and(|s| s.is_file()) {
                return Ok(Self::build_roslyn_command(server_path, binary_args));
            }
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let rid = Self::get_platform_rid();
        let package_id = format!("{ROSLYN_PACKAGE_PREFIX}.{rid}");
        let version = self.nuget.get_latest_version(&package_id)?;
        let version_dir = format!("{ROSLYN_ID}-{version}");

        let already_installed = Self::find_roslyn_path(rid, &version_dir)
            .is_ok_and(|sp| fs::metadata(sp.as_str()).is_ok_and(|s| s.is_file()));

        if !already_installed {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            self.nuget
                .download_and_extract(&package_id, &version, &version_dir)?;

            remove_outdated_versions(ROSLYN_ID, &version_dir)?;
        }

        let server_path = Self::find_roslyn_path(rid, &version_dir)?;
        if let ServerPath::Exe(ref path) = server_path {
            zed::make_file_executable(path)?;
        }

        let command = Self::build_roslyn_command(&server_path, binary_args);
        self.cached_roslyn_path = Some(server_path);
        Ok(command)
    }

    fn roslyn_workspace_configuration(
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        let user_settings = LspSettings::for_worktree(ROSLYN_ID, worktree)
            .ok()
            .and_then(|s| s.settings);

        let mut config = zed::serde_json::json!({
            // Disable code lenses that show "Unknown Command" in Zed
            "csharp|code_lens.dotnet_enable_references_code_lens": false,
            "csharp|code_lens.dotnet_enable_tests_code_lens": false,
            // Enable inlay hints
            "csharp|inlay_hints.dotnet_enable_inlay_hints_for_parameters": true,
            "csharp|inlay_hints.dotnet_enable_inlay_hints_for_literal_parameters": true,
            "csharp|inlay_hints.dotnet_enable_inlay_hints_for_indexer_parameters": true,
            "csharp|inlay_hints.dotnet_enable_inlay_hints_for_object_creation_parameters": true,
            "csharp|inlay_hints.dotnet_enable_inlay_hints_for_other_parameters": true,
            "csharp|inlay_hints.csharp_enable_inlay_hints_for_types": true,
            "csharp|inlay_hints.csharp_enable_inlay_hints_for_implicit_variable_types": true,
            "csharp|inlay_hints.csharp_enable_inlay_hints_for_lambda_parameter_types": true,
            "csharp|inlay_hints.csharp_enable_inlay_hints_for_implicit_object_creation": true,
            "csharp|inlay_hints.csharp_enable_inlay_hints_for_collection_expressions": true,
        });

        // Merge user settings
        if let Some(zed::serde_json::Value::Object(settings_map)) = user_settings {
            let config_map = config.as_object_mut().unwrap();
            for (key, value) in settings_map {
                if key.contains('|') {
                    if let zed::serde_json::Value::Object(nested) = value {
                        for (nk, nv) in nested {
                            config_map.insert(format!("{key}.{nk}"), nv);
                        }
                    }
                } else if key.contains('.') {
                    config_map.insert(key, value);
                }
            }
        }

        Ok(Some(config))
    }
}

// -------------------------------------------------------------------------
// csharp-ls helpers
// -------------------------------------------------------------------------

impl RazorExtension {
    fn csharp_ls_command(worktree: &zed::Worktree) -> Result<zed::Command> {
        let binary_settings = LspSettings::for_worktree(CSHARP_LS_ID, worktree)
            .ok()
            .and_then(|s| s.binary);
        let binary_args = binary_settings.as_ref().and_then(|s| s.arguments.clone());

        let command = if let Some(path) = binary_settings.and_then(|s| s.path) {
            path
        } else {
            CSHARP_LS_BINARY.to_string()
        };

        // Default args: enable razor support
        let args = binary_args.unwrap_or_else(|| {
            vec![
                "--features".to_string(),
                "razor-support".to_string(),
            ]
        });

        Ok(zed::Command {
            command,
            args,
            env: Default::default(),
        })
    }

    fn csharp_ls_workspace_configuration(
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        let user_settings = LspSettings::for_worktree(CSHARP_LS_ID, worktree)
            .ok()
            .and_then(|s| s.settings);

        // Default: enable razor support via workspace config as well
        let mut config = zed::serde_json::json!({
            "csharp": {
                "razorSupport": true,
            }
        });

        // Merge user settings
        if let Some(zed::serde_json::Value::Object(settings_map)) = user_settings {
            let config_map = config.as_object_mut().unwrap();
            for (key, value) in settings_map {
                config_map.insert(key, value);
            }
        }

        Ok(Some(config))
    }
}

// -------------------------------------------------------------------------
// Extension trait
// -------------------------------------------------------------------------

impl zed::Extension for RazorExtension {
    fn new() -> Self {
        Self {
            cached_roslyn_path: None,
            nuget: NuGetClient::new(),
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        match language_server_id.as_ref() {
            ROSLYN_ID => self.roslyn_command(language_server_id, worktree),
            CSHARP_LS_ID => Self::csharp_ls_command(worktree),
            other => Err(format!("unknown language server: {other}")),
        }
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        match language_server_id.as_ref() {
            ROSLYN_ID => Self::roslyn_workspace_configuration(worktree),
            CSHARP_LS_ID => Self::csharp_ls_workspace_configuration(worktree),
            _ => Ok(None),
        }
    }
}

zed::register_extension!(RazorExtension);

// --- Utility functions ---

fn absolute_path(path: &str) -> Result<String> {
    let cwd = std::env::current_dir()
        .map_err(|e| format!("failed to resolve extension working directory: {e}"))?;
    Ok(cwd.join(path).to_string_lossy().into_owned())
}

fn remove_outdated_versions(prefix: &str, current_version_dir: &str) -> Result<()> {
    let entries =
        fs::read_dir(".").map_err(|e| format!("failed to list working directory: {e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to read directory entry: {e}"))?;
        if let Some(name) = entry.file_name().to_str() {
            if name.starts_with(prefix) && name != current_version_dir {
                fs::remove_dir_all(entry.path()).ok();
            }
        }
    }
    Ok(())
}

enum ServerPath {
    Exe(String),
    Dll(String),
}

impl ServerPath {
    fn as_str(&self) -> &str {
        match self {
            ServerPath::Exe(p) | ServerPath::Dll(p) => p,
        }
    }
}
