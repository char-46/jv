// JVM vendor-specific implementations

/// Get display name for a JVM vendor
pub fn get_vendor_display_name(vendor: &str) -> &str {
    match vendor {
        "temurin" => "Eclipse Temurin",
        "semeru" => "Eclipse Semeru (IBM)",
        "corretto" => "Amazon Corretto",
        "openjdk" => "OpenJDK",
        "oracle" => "Oracle JDK",
        "ibm" => "IBM JDK",
        "openj9" => "OpenJ9",
        _ => vendor,
    }
}