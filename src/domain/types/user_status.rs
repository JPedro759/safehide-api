use std::fmt;
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserStatus {
    Active,
    Locked,
    Disabled,
}

impl UserStatus {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Locked => "Locked",
            Self::Disabled => "Disabled",
        }
    }

    pub const fn can_login(&self) -> bool {
        matches!(self, Self::Active)
    }

    pub const fn can_transition_to(&self, next: Self) -> bool {
        use UserStatus::*;
        matches!(
            (self, next),
            (Active, Locked) | (Locked, Active) | (Active, Disabled) | (Locked, Disabled)
        )
    }
}

impl fmt::Display for UserStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Error)]
#[error("invalid user status: {0}")]
pub struct ParseUserStatusError(String);

impl FromStr for UserStatus {
    type Err = ParseUserStatusError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Active" => Ok(Self::Active),
            "Locked" => Ok(Self::Locked),
            "Disabled" => Ok(Self::Disabled),
            other => Err(ParseUserStatusError(other.to_owned())),
        }
    }
}