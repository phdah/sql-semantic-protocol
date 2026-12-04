//! Shared canonical-dialect filter for the TASK-85 parent acceptance loops.

use crate::common::DIALECTS;

/// Canonical runtime dialects. `postgres` is an alias of `postgresql`, not a
/// fourteenth dialect, so the shared acceptance loops skip the alias.
pub fn canonical_dialects() -> impl Iterator<Item = &'static str> {
    DIALECTS
        .iter()
        .copied()
        .filter(|dialect| *dialect != "postgres")
}
