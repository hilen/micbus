use std::path::{Path, PathBuf};

use anyhow::Result;

const TARGET: &str = "/Library/Audio/Plug-Ins/HAL/MicBus.driver";

pub fn bundle_path() -> Option<PathBuf> {
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("driver/MicBus.driver");
    if dev.exists() {
        return Some(dev);
    }
    let exe = std::env::current_exe().ok()?;
    let resources = exe
        .parent()?
        .parent()?
        .join("Resources/driver/MicBus.driver");
    resources.exists().then_some(resources)
}

#[cfg(target_os = "macos")]
pub fn install(bundle: &Path) -> Result<()> {
    use anyhow::bail;

    let script = format!(
        r#"do shell script "mkdir -p /Library/Audio/Plug-Ins/HAL && rm -rf {TARGET} && cp -R '{src}' {TARGET} && chown -R root:wheel {TARGET} && killall coreaudiod" with administrator privileges with prompt "MicBus installs its virtual audio device, MicBus 2ch, into /Library/Audio/Plug-Ins/HAL and restarts the macOS audio system. Call apps can then pick MicBus 2ch as the microphone.""#,
        src = bundle.display(),
    );
    let output = std::process::Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()?;
    if !output.status.success() {
        bail!(
            "driver install failed, {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn install(bundle: &Path) -> Result<()> {
    anyhow::bail!(
        "the virtual device driver {} installs only on macOS",
        bundle.display()
    )
}
