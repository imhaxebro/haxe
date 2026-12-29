//! Offline build: network access is disabled at compile time (WinHTTP removed).
use windows::core::{Error, Result};
use windows::Win32::Foundation::E_ACCESSDENIED;

fn disabled() -> Error {
    Error::new(E_ACCESSDENIED, "Offline build: network access is disabled")
}

pub fn get(_url: &str) -> Result<String> {
    Err(disabled())
}

/// The server has answered that there is no such thing.
pub fn missing(_e: &Error) -> bool {
    false
}

/// Network fetching is disabled in this offline build.
pub fn fetch(_url: &str, _limit: usize, _so_far: impl FnMut(usize)) -> Result<Vec<u8>> {
    Err(disabled())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_is_disabled() {
        assert!(get("https://example.com").is_err());
        assert!(fetch("https://example.com", 10, |_| {}).is_err());
        assert!(fetch("http://example.com", 10, |_| {}).is_err());
    }
}
