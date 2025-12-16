use anyhow::Result;
use std::env;

/// Console handler for Windows
pub struct ConsoleHandler;

impl ConsoleHandler {
    /// Check if running in Windows Terminal or compatible console
    pub fn is_modern_terminal() -> bool {
        Self::is_windows_terminal()
            || env::var("ConEmuANSI").is_ok()
            || env::var("TERM").is_ok()
            || env::var("COLORTERM").is_ok()
    }

    /// Check if running in Windows Terminal
    pub fn is_windows_terminal() -> bool {
        // Check WT_SESSION environment variable
        env::var("WT_SESSION").is_ok()
            || env::var("WT_PROFILE_ID").is_ok()
            || env::var("WSL_DISTRO_NAME").is_ok()
            || env::var("TERM_PROGRAM").as_deref() == Ok("vscode")
            || env::var("TERM_PROGRAM").as_deref() == Ok("Windows Terminal")
    }

    /// Get command to elevate in the same console
    pub fn get_elevation_command() -> Result<String> {
        let current_exe = env::current_exe()?;
        let args: Vec<String> = env::args().skip(1).collect();
        let all_args = args.join(" ");

        if Self::is_windows_terminal() {
            // For Windows Terminal, we can use wt with elevation in a new tab
            let command = format!(
                "wt new-tab --title \"jv (Administrator)\" --suppressApplicationTitle powershell -NoProfile -Command \"Start-Process '{}' -ArgumentList '{}' -Verb RunAs -Wait; exit\"",
                current_exe.display(),
                all_args
            );
            Ok(command)
        } else {
            // For regular console, provide instructions
            Ok(format!(
                "Start-Process '{}' -ArgumentList '{}' -Verb RunAs -Wait",
                current_exe.display(),
                all_args
            ))
        }
    }

    /// Elevate with modern terminal support
    pub fn elevate_in_same_console() -> Result<()> {
        let current_exe = env::current_exe()?;
        let args: Vec<String> = env::args().skip(1).collect();
        let args_str = args.join(" ");

        // Print information
        eprintln!();
        eprintln!("✨ Administrator privileges required to create symbolic links.");
        eprintln!();

        if Self::is_modern_terminal() {
            eprintln!("🚀 Opening new terminal tab as administrator...");
            eprintln!();

            // Try different modern terminals
            #[cfg(windows)]
            {
                use std::process::Command;

                // Try Windows Terminal first
                if env::var("WT_SESSION").is_ok() {
                    let wt_cmd = format!(
                        "wt new-tab --title \"jv (Admin)\" powershell -NoProfile -Command \"Start-Process '{}' -ArgumentList '{}' -Verb RunAs -Wait; Read-Host 'Press Enter to close'\"",
                        current_exe.display(),
                        args_str
                    );

                    if Command::new("cmd").arg("/c").arg(&wt_cmd).spawn().is_ok() {
                        eprintln!("✓ Windows Terminal tab opened!");
                        eprintln!();
                        eprintln!("Command will execute in the new tab.");
                        eprintln!("You can return here when it completes.");
                        eprintln!();
                    }
                }
                // Try ConEmu
                else if env::var("ConEmuANSI").is_ok() {
                    let cmd = format!("ConEmuC.exe /Admin /c \"{} {}\"", current_exe.display(), args_str);
                    Command::new("cmd").arg("/c").arg(&cmd).spawn().ok();
                }
                // Default to PowerShell
                else {
                    let ps_cmd = format!(
                        "Start-Process powershell -ArgumentList '-NoProfile', '-Command', \"Start-Process '{}' -ArgumentList '{}' -Verb RunAs -Wait\" -Verb RunAs",
                        current_exe.display(),
                        args_str
                    );
                    Command::new("powershell").arg("-Command").arg(&ps_cmd).spawn().ok();
                }
            }
        } else {
            eprintln!("Please run one of the following:");
            eprintln!();
            eprintln!("📋 Option 1 - PowerShell as Administrator:");
            eprintln!("  Start-Process '{}' -ArgumentList '{}' -Verb RunAs",
                current_exe.display(),
                args_str
            );
            eprintln!();
            eprintln!("📋 Option 2 - Command Prompt as Administrator:");
            eprintln!("  jv {}", args_str);
            eprintln!();
            eprintln!("📋 Option 3 - Right-click Command Prompt → Run as administrator");
        }

        eprintln!();
        eprintln!("💡 Tip: Use Windows Terminal for the best experience!");
        eprintln!();
        eprint!("Press Enter to exit...");
        use std::io;
        let _ = io::stdin().read_line(&mut String::new());

        std::process::exit(0);
    }
}