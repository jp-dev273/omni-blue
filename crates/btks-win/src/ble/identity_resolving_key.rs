use crate::ble::error::BleDeviceError;
use std::fmt;

const IDENTITY_RESOLVING_KEY_LENGTH: usize = 16;

#[derive(PartialEq)]
pub struct IdentityResolvingKey([u8; IDENTITY_RESOLVING_KEY_LENGTH]);

impl IdentityResolvingKey {
    pub fn new(irk: &[u8]) -> Result<IdentityResolvingKey, BleDeviceError> {
        match irk.try_into() {
            Ok(irk) => Ok(IdentityResolvingKey(irk)),
            Err(_) => Err(BleDeviceError::InvalidIdentityResolvingKeyLength(irk.len())),
        }
    }
}

impl fmt::Debug for IdentityResolvingKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("IdentityResolvingKey(<Hidden>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_resolving_key_shorter_than_16_fails() {
        const SHORT_IDENTITY_RESOLVING_KEY_LENGTH: usize = 15;
        let short_identity_resolving_key = [55; SHORT_IDENTITY_RESOLVING_KEY_LENGTH];

        let result = IdentityResolvingKey::new(&short_identity_resolving_key);

        assert_eq!(
            result,
            Err(BleDeviceError::InvalidIdentityResolvingKeyLength(
                SHORT_IDENTITY_RESOLVING_KEY_LENGTH
            ))
        )
    }

    #[test]
    fn identity_resolving_key_longer_than_16_fails() {
        const LONG_IDENTITY_RESOLVING_KEY_LENGTH: usize = 17;
        let long_identity_resolving_key = [55; LONG_IDENTITY_RESOLVING_KEY_LENGTH];

        let result = IdentityResolvingKey::new(&long_identity_resolving_key);

        assert_eq!(
            result,
            Err(BleDeviceError::InvalidIdentityResolvingKeyLength(
                LONG_IDENTITY_RESOLVING_KEY_LENGTH
            ))
        )
    }

    #[test]
    fn identity_resolving_key_of_16_is_accepted() {
        const EXPECTED_IDENTITY_RESOLVING_KEY_LENGTH: usize = 16;
        let valid_identity_resolving_key = [55; EXPECTED_IDENTITY_RESOLVING_KEY_LENGTH];

        let result = IdentityResolvingKey::new(&valid_identity_resolving_key);

        assert_eq!(
            result,
            Ok(IdentityResolvingKey(valid_identity_resolving_key))
        )
    }

    #[test]
    fn identity_resolving_key_should_not_be_exposed_on_debug() {
        const EXPECTED_IDENTITY_RESOLVING_KEY_LENGTH: usize = 16;
        let valid_identity_resolving_key = [55; EXPECTED_IDENTITY_RESOLVING_KEY_LENGTH];

        let result = IdentityResolvingKey::new(&valid_identity_resolving_key).unwrap();

        assert_eq!(format!("{:?}", result), "IdentityResolvingKey(<Hidden>)");
    }
}
