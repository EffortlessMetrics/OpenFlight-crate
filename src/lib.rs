//! Crates.io reservation package for the existing OpenFlight project.
//!
//! OpenFlight already exists as an EffortlessMetrics Rust project for
//! real-time flight simulation input, device integration, simulator adapters,
//! and control-surface work.
//!
//! This `0.0.1` crate does not expose the production API yet.

/// Returns the current crates.io package status.
#[must_use]
pub const fn status() -> &'static str {
    "openflight crates.io reservation"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_identifies_reservation_package() {
        assert_eq!(status(), "openflight crates.io reservation");
    }
}
