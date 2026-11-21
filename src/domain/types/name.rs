use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name(String);

#[derive(Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum NameError {
    #[error("Empty name")]
    Empty,
    
    #[error("Very long name (máx. {0})")]
    TooLong(usize),
    
    #[error("Invalid character {0:?} in name")]
    InvalidCharacter(char),
}

impl Name {
    pub const MAX_LEN: usize = 100;

    pub fn new(input: &str) -> Result<Self, NameError> {
        let s = input.trim();
        if s.is_empty() {
            return Err(NameError::Empty);
        }

        if s.chars().count() > Self::MAX_LEN {
            return Err(NameError::TooLong(Self::MAX_LEN));
        }
        Ok(Self(s.to_owned()))
    }

    pub fn as_str(&self) -> &str { &self.0 }
}