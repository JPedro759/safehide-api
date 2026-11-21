use email_address::EmailAddress;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(EmailAddress);

impl Email {
    pub fn parse(raw: &str) -> Result<Self, String> {
        raw.trim()
            .parse::<EmailAddress>()
            .map(Email)
            .map_err(|e| format!("Invalid e-mail: {e}"))
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}