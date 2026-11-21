use std::sync::LazyLock;
use argon2::{
    password_hash::{self, phc::PasswordHash as PhcString, PasswordHasher, PasswordVerifier},
    Algorithm, Argon2, Params, Version
};
use passcheck::PasswordChecker;
use thiserror::Error;

static ARGON2: LazyLock<Argon2<'static>> = LazyLock::new(|| {
    // m = 19 MiB, t = 2, p = 1 (mínimo recomendado pela OWASP)
    let params = Params::new(19 * 1024, 2, 1, None)
        .expect("parâmetros Argon2 inválidos");

    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
});

static CHECKER: LazyLock<PasswordChecker<'static>> = LazyLock::new(|| {
    PasswordChecker::new()
        .min_length(8, None)
        .require_upper_lower(None)
        .require_number(Some("Password must include at least one digit"))
        .require_special_char(None)
});

#[derive(Debug, Error)]
pub enum PasswordError {
    /// Senha não atende à política (mensagens do passcheck)
    #[error("Weak password: {}", .0.join("; "))]
    Weak(Vec<String>),
    
    #[error("Error generating hash: {0}")]
    Hashing(#[from] password_hash::Error)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PasswordHash(String);

impl PasswordHash {
    pub fn new(password: String) -> Result<Self, PasswordError> {
        CHECKER
            .validate(&*password)
            .map_err(|errs| PasswordError::Weak(errs.into_iter().map(|e| e.to_string()).collect()))?;

        let phc = ARGON2.hash_password(password.as_bytes()).map_err(PasswordError::Hashing)?;

        Ok(Self(phc.to_string()))
    }

    pub fn from_phc(s: String) -> Result<Self, password_hash::Error> {
        PhcString::new(&s)?;
        Ok(Self(s))
    }

    pub fn verify(&self, candidate: &str) -> bool {
        let Ok(parsed) = PhcString::new(&self.0) else { return false };
        ARGON2.verify_password(candidate.as_bytes(), &parsed).is_ok()
    }

    pub fn as_str(&self) -> &str { &self.0 }
}