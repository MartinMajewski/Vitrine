//! The Meshy API key in the macOS login Keychain (constitution: secrets never in git or files).

const SERVICE: &str = "net.martinmajewski.vitrine";
const ACCOUNT: &str = "meshy-api-key";

/// The stored key, if any.
pub fn load() -> Option<String> {
    load_as(ACCOUNT)
}

/// Stores (or replaces) the key.
pub fn store(key: &str) -> Result<(), String> {
    store_as(ACCOUNT, key)
}

/// Removes the key; a missing key is not an error.
pub fn delete() {
    delete_as(ACCOUNT);
}

#[cfg(target_os = "macos")]
fn load_as(account: &str) -> Option<String> {
    let bytes = security_framework::passwords::get_generic_password(SERVICE, account).ok()?;
    String::from_utf8(bytes).ok().filter(|k| !k.is_empty())
}

#[cfg(target_os = "macos")]
fn store_as(account: &str, key: &str) -> Result<(), String> {
    security_framework::passwords::set_generic_password(SERVICE, account, key.as_bytes())
        .map_err(|e| e.to_string())
}

#[cfg(target_os = "macos")]
fn delete_as(account: &str) {
    let _ = security_framework::passwords::delete_generic_password(SERVICE, account);
}

// shortcut: no secure store off macOS (Vitrine is macOS-only); add one if it ever ports.
#[cfg(not(target_os = "macos"))]
fn load_as(_: &str) -> Option<String> {
    None
}

#[cfg(not(target_os = "macos"))]
fn store_as(_: &str, _: &str) -> Result<(), String> {
    Err("No secure key store on this system.".into())
}

#[cfg(not(target_os = "macos"))]
fn delete_as(_: &str) {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Touches the real login Keychain under a test-only account; macOS may ask for permission,
    /// so it runs only on request: `cargo test -p vitrine-meshy -- --ignored`.
    #[test]
    #[ignore]
    #[cfg(target_os = "macos")]
    fn round_trip() {
        let account = "meshy-api-key-test";
        delete_as(account);
        assert_eq!(load_as(account), None);
        store_as(account, "msy_test").unwrap();
        assert_eq!(load_as(account).as_deref(), Some("msy_test"));
        store_as(account, "msy_test2").unwrap();
        assert_eq!(load_as(account).as_deref(), Some("msy_test2"));
        delete_as(account);
        assert_eq!(load_as(account), None);
    }
}
