use anyhow::{Context, Result};
use log::{debug, warn};
use std::path::Path;
use tokio::fs;

/// Symbolic link manager for Java
pub struct SymlinkManager;

impl SymlinkManager {
    /// Request administrator privileges (public method)
    pub fn request_admin() -> Result<()> {
        #[cfg(windows)]
        {
            request_admin_privileges_internal()
        }
        #[cfg(not(windows))]
        {
            Err(anyhow::anyhow!(
                "Privilege elevation not supported on this platform"
            ))
        }
    }
    /// Create a symbolic link to Java bin directory
    pub async fn create_java_symlink(target_path: &Path, link_path: &Path) -> Result<()> {
        // Check if running with admin privileges on Windows
        #[cfg(windows)]
        {
            if !is_admin() {
                // Try to request elevation
                if let Err(e) = request_admin_privileges_internal() {
                    warn!("Failed to request administrator privileges: {}", e);
                    warn!("Creating symbolic links requires administrator privileges");
                    warn!("Please run this command as administrator");
                    return Err(anyhow::anyhow!(
                        "Insufficient privileges to create symbolic link. Please run as administrator."
                    ));
                }
            }
        }

        debug!(
            "Creating symlink: {} -> {}",
            link_path.display(),
            target_path.display()
        );

        // Remove existing link if it exists
        if link_path.exists() {
            debug!("Removing existing link at {}", link_path.display());
            if link_path.is_dir() {
                fs::remove_dir_all(link_path)
                    .await
                    .context("Failed to remove existing directory symlink")?;
            } else {
                fs::remove_file(link_path)
                    .await
                    .context("Failed to remove existing file symlink")?;
            }
        }

        // Ensure parent directory exists
        if let Some(parent) = link_path.parent() {
            fs::create_dir_all(parent)
                .await
                .context("Failed to create parent directory")?;
        }

        // Create the symbolic link
        #[cfg(windows)]
        {
            std::os::windows::fs::symlink_dir(target_path, link_path)
                .context("Failed to create directory symbolic link")?;
        }

        #[cfg(not(windows))]
        {
            std::os::unix::fs::symlink(target_path, link_path)
                .context("Failed to create symbolic link")?;
        }

        debug!("Symlink created successfully");
        Ok(())
    }

    /// Remove a symbolic link
    pub async fn remove_symlink(link_path: &Path) -> Result<()> {
        if !link_path.exists() {
            debug!("Symlink does not exist at {}", link_path.display());
            return Ok(());
        }

        debug!("Removing symlink at {}", link_path.display());

        if link_path.is_dir() {
            fs::remove_dir_all(link_path)
                .await
                .context("Failed to remove directory symlink")?;
        } else {
            fs::remove_file(link_path)
                .await
                .context("Failed to remove file symlink")?;
        }

        debug!("Symlink removed successfully");
        Ok(())
    }

    /// Check if a path is a symbolic link
    pub async fn is_symlink(path: &Path) -> bool {
        fs::symlink_metadata(path)
            .await
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
    }

    /// Get the target of a symbolic link
    pub async fn read_link(path: &Path) -> Result<std::path::PathBuf> {
        fs::read_link(path)
            .await
            .context("Failed to read symbolic link target")
    }
}

/// Check if the current process has administrator privileges (Windows only)
#[cfg(windows)]
pub fn is_admin() -> bool {
    use windows::Win32::Foundation::*;
    use windows::Win32::Security::*;
    use windows::Win32::System::Threading::*;

    unsafe {
        // Get current process token
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }

        // Get token elevation
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = size_of::<TOKEN_ELEVATION>() as u32;
        let result = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut _),
            size,
            &mut size,
        );

        // Check if elevated
        result.is_ok() && elevation.TokenIsElevated != 0
    }
}

/// Check if the current process has administrator privileges (Unix fallback)
#[cfg(not(windows))]
fn is_admin() -> bool {
    // On Unix, check if running as root
    nix::unistd::getuid().is_root()
}

/// Request administrator privileges and restart the application (Windows only)
#[cfg(windows)]
pub fn request_admin_privileges() -> Result<()> {
    // For now, just return an error asking user to run as admin
    Err(anyhow::anyhow!(
        "Please run this command as administrator to create symbolic links"
    ))
}

/// Request administrator privileges and restart the application (Windows only)
#[cfg(windows)]
fn request_admin_privileges_internal() -> Result<()> {
    use crate::admin_executor::AdminExecutor;

    AdminExecutor::execute()
}

/// Request administrator privileges and restart the application (Unix fallback)
#[cfg(not(windows))]
pub fn request_admin_privileges() -> Result<()> {
    Err(anyhow::anyhow!(
        "Privilege elevation not supported on this platform"
    ))
}
