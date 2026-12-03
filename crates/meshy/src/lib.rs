//! Meshy account access (029): list the finished models of an account, download their files,
//! and keep the API key in the macOS Keychain. No UI here; the app runs these calls on threads.
mod client;
mod item;
pub mod keychain;

pub use client::{Client, PAGE_SIZE, list_url, status_error};
pub use item::{Item, Kind, Page, merge, parse_page};

use std::fmt;

/// What went wrong, in words the owner can act on. Never carries the key.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// Meshy refused the API key (401).
    Unauthorized,
    /// A download link is no longer valid (403/404); a refresh gets new ones.
    Expired,
    /// No connection, timeout, TLS or similar.
    Network(String),
    /// Meshy answered with an unexpected status.
    Server(u16),
    /// The answer was not what Meshy is documented to send.
    Parse(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Unauthorized => {
                write!(f, "Meshy rejected the API key. Check it and log in again.")
            }
            Error::Expired => write!(
                f,
                "This download link has expired. Press Refresh and try again."
            ),
            Error::Network(e) => {
                write!(f, "Can't reach Meshy. Check the internet connection. ({e})")
            }
            Error::Server(code) => {
                write!(f, "Meshy had a problem (status {code}). Try again later.")
            }
            Error::Parse(e) => write!(f, "Meshy sent an answer Vitrine doesn't understand. ({e})"),
        }
    }
}

impl std::error::Error for Error {}
