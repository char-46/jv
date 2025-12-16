/// Process detection utilities
use std::env;

/// Detect the type of the parent process/shell
pub fn detect_parent_shell() -> ShellType {
        if cfg!(windows) {
            // Use multiple indicators to improve accuracy

            // 1. Check for CMD prompt environment variable
            // CMD sets PROMPT, PowerShell doesn't (uses a function instead)
            let has_cmd_prompt = if let Ok(prompt) = env::var("PROMPT") {
                prompt.contains('$')  // CMD prompts use $ syntax like $P$G
            } else {
                false
            };

            // 2. Check for PowerShell-specific environment variables
            let has_ps_module_path = env::var("PSModulePath").is_ok();
            let has_ps_execution_policy = env::var("PSExecutionPolicyPreference").is_ok();

            // 3. Check for other PowerShell variables that don't exist in CMD
            let has_ps_version_table = env::var("PSHOME").is_ok();  // This is sometimes set as env var

            // Decision logic based on indicators
            if has_cmd_prompt {
                ShellType::Cmd
            } else if (has_ps_module_path && !has_cmd_prompt) ||
                      (has_ps_execution_policy) ||
                      (has_ps_module_path && has_ps_version_table) {
                ShellType::PowerShell
            } else {
                // When uncertain, prefer CMD as it's more common
                ShellType::Cmd
            }
        } else {
            // On Unix-like systems, check SHELL environment variable
            if let Ok(shell) = env::var("SHELL") {
                if shell.contains("bash") {
                    ShellType::Bash
                } else if shell.contains("zsh") {
                    ShellType::Zsh
                } else if shell.contains("fish") {
                    ShellType::Fish
                } else if shell.contains("csh") || shell.contains("tcsh") {
                    ShellType::Csh
                } else {
                    ShellType::Unknown
                }
            } else {
                ShellType::Unknown
            }
        }
    }

#[derive(Debug, Clone, Copy)]
pub enum ShellType {
        Cmd,
        PowerShell,
        Bash,
        Zsh,
        Fish,
        Csh,
        Unknown,
  }

impl ShellType {
        pub fn get_commands(&self, java_home: &str) -> Vec<String> {
            match self {
                ShellType::Cmd => vec![
                    format!("set JAVA_HOME={}", java_home),
                    "set PATH=%JAVA_HOME%\\bin;%PATH%".to_string(),
                ],
                ShellType::PowerShell => vec![
                    format!("$env:JAVA_HOME = '{}'", java_home),
                    "$env:PATH = \"$env:JAVA_HOME\\bin;$env:PATH\"".to_string(),
                ],
                ShellType::Bash | ShellType::Zsh => vec![
                    format!("export JAVA_HOME={}", java_home),
                    format!("export PATH={}:$JAVA_HOME/bin", java_home),
                ],
                ShellType::Fish => vec![
                    format!("set -x JAVA_HOME {}", java_home),
                    "set -x PATH $JAVA_HOME/bin $PATH".to_string(),
                ],
                ShellType::Csh => vec![
                    format!("setenv JAVA_HOME {}", java_home),
                    "setenv PATH ${JAVA_HOME}/bin:$PATH".to_string(),
                ],
                ShellType::Unknown => vec![
                    "# Could not detect shell type".to_string(),
                    format!("# Please set JAVA_HOME={}", java_home),
                    "# And add $JAVA_HOME/bin to your PATH".to_string(),
                ],
            }
        }
}