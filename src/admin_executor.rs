use anyhow::Result;
use std::io;

/// Administrator executor with advanced I/O handling
pub struct AdminExecutor;

impl AdminExecutor {
    /// Execute command as administrator with the best available method
    pub fn execute() -> Result<()> {
        #[cfg(windows)]
        {
            // Try different methods in order of preference
            if let Err(e) = Self::try_powershell_no_window() {
                eprintln!("PowerShell method failed: {}", e);

                if let Err(e) = Self::try_batch_file() {
                    eprintln!("Batch file method failed: {}", e);

                    // Fallback to instructions
                    Self::show_instructions()?;
                }
            }
        }

        #[cfg(not(windows))]
        {
            Self::execute_unix()?;
        }

        Ok(())
    }

    /// Method 1: PowerShell with -NoNewWindow
    #[cfg(windows)]
    fn try_powershell_no_window() -> Result<()> {
        let current_exe = std::env::current_exe()?;
        let args: Vec<String> = std::env::args().collect();

        // Create a simple PowerShell script that runs elevated
        let script = format!(r#"
# Check if running as administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (-not $isAdmin) {{
    Write-Host "Requesting administrator privileges..."
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = "{}"
    $psi.Arguments = "{}"
    $psi.Verb = "RunAs"
    $psi.UseShellExecute = $true
    $process = [System.Diagnostics.Process]::Start($psi)
    $process.WaitForExit()
    exit $process.ExitCode
}} else {{
    # Already admin, run the command
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = "{}"
    $psi.Arguments = "{}"
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.RedirectStandardInput = $true
    $process = [System.Diagnostics.Process]::Start($psi)
    $process.WaitForExit()
    exit $process.ExitCode
}}
"#,
            current_exe.display(),
            args[1..].join(" "),
            current_exe.display(),
            args[1..].join(" ")
        );

        // Execute PowerShell
        let mut child = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &script
            ])
            .spawn()?;

        let status = child.wait()?;
        if !status.success() {
            std::process::exit(status.code().unwrap_or(1));
        }

        Ok(())
    }

    /// Method 2: Create and execute a batch file
    #[cfg(windows)]
    fn try_batch_file() -> Result<()> {
        let current_exe = std::env::current_exe()?;
        let args: Vec<String> = std::env::args().collect();

        // Build command line
        let mut cmd_line = format!("\"{}\"", current_exe.display());
        for arg in &args[1..] {
            cmd_line.push_str(" \"");
            cmd_line.push_str(arg);
            cmd_line.push('\"');
        }

        // Create batch file content
        let mut batch_content = String::new();
        batch_content.push_str("@echo off\n");
        batch_content.push_str("setlocal\n");
        batch_content.push_str("echo Running jv with elevated privileges...\n");
        batch_content.push_str("echo.\n");

        // Write command to execute
        batch_content.push_str(&cmd_line);
        batch_content.push('\n');

        batch_content.push_str("echo.\n");
        batch_content.push_str("echo Command completed. Press any key to continue...\n");
        batch_content.push_str("pause > nul\n");

        // Write batch file
        let temp_dir = std::env::temp_dir();
        let batch_file = temp_dir.join("jv_admin.bat");
        std::fs::write(&batch_file, batch_content)?;

        // Run batch file with elevation and I/O inheritance
        let mut child = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NoNewWindow",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &format!("Start-Process '{}' -Verb RunAs -Wait", batch_file.display())
            ])
            .spawn()?;

        let status = child.wait()?;
        if !status.success() {
            return Err(anyhow::anyhow!("Elevation failed"));
        }

        // Clean up
        let _ = std::fs::remove_file(&batch_file);

        Ok(())
    }

    /// Show manual instructions
    #[cfg(windows)]
    fn show_instructions() -> Result<()> {
        let current_exe = std::env::current_exe()?;
        let args: Vec<String> = std::env::args().collect();

        eprintln!("\n⚠️  Automatic elevation not available.");
        eprintln!("\nPlease run one of the following:\n");

        // Option 1: PowerShell
        let mut ps_args = String::new();
        for arg in &args[1..] {
            if ps_args.is_empty() {
                ps_args.push_str(&format!("\"{}\"", arg));
            } else {
                ps_args.push_str(&format!(" \"{}\"", arg));
            }
        }
        eprintln!("📍 PowerShell:");
        eprintln!("  Start-Process '{}' -ArgumentList {} -Verb RunAs",
            current_exe.display(), ps_args);
        eprintln!();

        // Option 2: Command Prompt
        eprintln!("📍 Command Prompt (as Administrator):");
        eprintln!("  jv {}", args.join(" "));
        eprintln!();

        // Option 3: Batch file
        let batch_file = std::env::current_exe()?.with_extension("bat");
        std::fs::write(&batch_file, format!("@echo off\njv {}\npause\n", args.join(" ")))?;
        eprintln!("📍 Batch file created: {}", batch_file.display());
        eprintln!();

        eprintln!("Press Enter after running the command...");
        let _ = io::stdin().read_line(&mut String::new());

        Ok(())
    }

    /// Execute on Unix systems
    #[cfg(not(windows))]
    fn execute_unix() -> Result<()> {
        let current_exe = std::env::current_exe()?;
        let args: Vec<String> = std::env::args().collect();

        // Try sudo
        let mut child = std::process::Command::new("sudo")
            .arg(&current_exe.to_string_lossy())
            .args(&args[1..])
            .spawn()?;

        let status = child.wait()?;
        if !status.success() {
            std::process::exit(status.code().unwrap_or(1));
        }

        Ok(())
    }
}