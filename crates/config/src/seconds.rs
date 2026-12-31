//! A time that a tester writes, as `60 s`.

use std::fmt;
use std::num::NonZeroU32;

/// A whole number of seconds, 1 or more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seconds(NonZeroU32);

impl Seconds {
    /// What a value of this type must be, in the words of each refusal.
    pub const MUST_BE: &'static str = "a whole number of seconds, 1 or more, with its unit";

    /// The time of `seconds`, or of 1 second for 0.
    #[must_use]
    pub const fn new(seconds: u32) -> Self {
        match NonZeroU32::new(seconds) {
            Some(seconds) => Self(seconds),
            None => Self(NonZeroU32::MIN),
        }
    }

    /// The time that `text` writes, as `60 s` or `60s`.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let digits = text.strip_suffix('s')?;
        let digits = digits.strip_suffix(' ').unwrap_or(digits);
        whole(digits).map(Self)
    }

    /// The time that a refusal of `text` proposes: its number, where it writes a
    /// number and no unit, or else 60 seconds.
    #[must_use]
    pub fn meant(text: &str) -> Self {
        whole(text).map_or(Self::new(60), Self)
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0.get()
    }
}

/// The number that `digits` writes in digits alone, when it is 1 or more.
fn whole(digits: &str) -> Option<NonZeroU32> {
    let all = digits.bytes().all(|byte| byte.is_ascii_digit());
    all.then(|| digits.parse().ok()).flatten()
}

impl fmt::Display for Seconds {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} s", self.0)
    }
}
