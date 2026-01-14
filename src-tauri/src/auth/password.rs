use anyhow::Result;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand_core::OsRng;

/// Hash a password using Argon2id
pub fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("Failed to hash password: {}", e))?
        .to_string();

    Ok(password_hash)
}

/// Verify a password against a hash
pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|e| anyhow::anyhow!("Failed to parse password hash: {}", e))?;

    let argon2 = Argon2::default();

    match argon2.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_and_verify_password() {
        let password = "MySecurePassword123!";
        let hash = hash_password(password).expect("Failed to hash password");

        // Correct password should verify
        assert!(verify_password(password, &hash).unwrap());

        // Incorrect password should not verify
        assert!(!verify_password("WrongPassword", &hash).unwrap());
    }

    #[test]
    fn test_different_passwords_different_hashes() {
        let password1 = "Password1";
        let password2 = "Password2";

        let hash1 = hash_password(password1).expect("Failed to hash password1");
        let hash2 = hash_password(password2).expect("Failed to hash password2");

        // Different passwords should produce different hashes
        assert_ne!(hash1, hash2);

        // Same password hashed twice should produce different hashes (due to different salts)
        let hash1_again = hash_password(password1).expect("Failed to hash password1 again");
        assert_ne!(hash1, hash1_again);
    }
}
