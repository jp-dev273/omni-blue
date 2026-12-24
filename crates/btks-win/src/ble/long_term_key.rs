use crate::ble::error::BleDeviceError;
use std::fmt;

const LONG_TERM_KEY_LENGTH: usize = 16;
#[derive(PartialEq)]
pub struct LongTermKey([u8; LONG_TERM_KEY_LENGTH]);

impl LongTermKey {
    pub fn new(ltk: &[u8]) -> Result<LongTermKey, BleDeviceError> {
        match ltk.try_into() {
            Ok(key) => Ok(LongTermKey(key)),
            Err(_) => Err(BleDeviceError::InvalidLongTermKeyLength(ltk.len())),
        }
    }
}

impl fmt::Debug for LongTermKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LongTermKey(<Hidden>)")
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_term_key_shorter_than_16_fails() {
        const SHORTER_LONG_TERM_KEY_LENGTH: usize = 15;
        let short_long_term_key = [55; SHORTER_LONG_TERM_KEY_LENGTH];

        let result = LongTermKey::new(&short_long_term_key);
        assert_eq!(
            result,
            Err(BleDeviceError::InvalidLongTermKeyLength(
                SHORTER_LONG_TERM_KEY_LENGTH
            ))
        );
    }

    #[test]
    fn long_term_key_longer_than_16_fails() {
        const LONGER_LONG_TERM_KEY_LENGTH: usize = 17;
        let longer_long_term_key = [55; LONGER_LONG_TERM_KEY_LENGTH];

        let result = LongTermKey::new(&longer_long_term_key);

        assert_eq!(
            result,
            Err(BleDeviceError::InvalidLongTermKeyLength(
                LONGER_LONG_TERM_KEY_LENGTH
            ))
        )
    }

    #[test]
    fn long_term_key_of_16_is_accepted() {
        const EXPECTED_LONG_TERM_KEY_LENGTH: usize = 16;
        let valid_long_term_key = [55; EXPECTED_LONG_TERM_KEY_LENGTH];

        let result = LongTermKey::new(&valid_long_term_key);

        assert_eq!(result, Ok(LongTermKey(valid_long_term_key)))
    }

    #[test]
    fn long_term_key_should_not_be_exposed_on_debug() {
        const EXPECTED_LONG_TERM_KEY_LENGTH: usize = 16;
        let valid_long_term_key = [55; EXPECTED_LONG_TERM_KEY_LENGTH];

        let result = LongTermKey::new(&valid_long_term_key).unwrap();

        assert_eq!(format!("{:?}", result), "LongTermKey(<Hidden>)");
    }
}
