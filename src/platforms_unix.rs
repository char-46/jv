// Unix-specific implementations
use crate::env::{set_env_var, update_path_with_java};
use anyhow::Result;

/// Modify the parent process environment on Unix systems
/// This exports environment variables that parent shell can read
pub fn modify_parent_env(key: &str, value: &str) -> Result<()> {
    // Set for current process
    set_env_var(key, value);

    // Print export command for user to run in their shell
    println!();
    println!("To apply {} to your current session, run:", key);
    println!("  export {}=\"{}\"", key, value);

    Ok(())
}

/// Update PATH in parent process environment
pub fn update_parent_path(java_bin: &str) -> Result<()> {
    // Unix uses : as path separator
    let new_path = update_path_with_java(java_bin, ':');
    set_env_var("PATH", &new_path);

    // Print export command for user to run in their shell
    println!();
    println!("To update PATH in your current session, run:");
    println!("  export PATH=\"{}\"", new_path);

    Ok(())
}
