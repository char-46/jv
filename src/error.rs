// Common error types and result types for the jv application

use anyhow::Result;
use semver::Version;

/// Common result type for version parsing operations
pub type VersionResult<T> = Result<T, Box<dyn std::error::Error>>;

/// Common result type for Java version parsing
pub type JavaVersionResult = VersionResult<Version>;

/// Common result type for I/O operations
pub type IoResult<T> = Result<T, std::io::Error>;

/// Common result type for configuration operations
pub type ConfigResult<T> = Result<T>;