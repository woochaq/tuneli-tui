use anyhow::Result;

/// Name of the release archive for this platform, as published by `.github/workflows/release.yml`.
/// The names do not contain the Rust target triple, so `self_update` cannot match them by itself.
fn release_asset_name() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("tuneli-tui-linux-amd64.tar.gz"),
        ("macos", "aarch64") => Some("tuneli-tui-macos-aarch64.tar.gz"),
        _ => None,
    }
}

/// Checks the GitHub repository for a newer release and updates the current executable if found.
pub fn update_binary() -> Result<String> {
    let status = self_update::backends::github::Update::configure()
        .repo_owner("woochaq")
        .repo_name("tuneli-tui")
        .bin_name("tuneli-tui")
        .asset_matcher(|assets| {
            let name = release_asset_name()?;
            assets.iter().find(|asset| asset.name() == name).cloned()
        })
        // No prompts or stdout output: both would break the running TUI
        .unattended()
        .current_version(env!("CARGO_PKG_VERSION"))
        .build()?
        .update()?;
        
    if status.is_updated() {
        Ok(format!("Successfully updated to v{}! Please restart the app.", status.version()))
    } else {
        Ok(format!("Already at the latest version (v{}).", status.version()))
    }
}
