use crate::ble::error::BleDeviceError;

const MINIMUM_KEY_LENGTH: u32 = 7;
const MAXIMUM_KEY_LENGTH: u32 = 16;

#[derive(Debug, PartialEq)]
pub struct KeyLength(u32);

impl KeyLength {
    pub fn new(length: u32) -> Result<KeyLength, BleDeviceError> {
        #[allow(clippy::manual_range_contains)]
        if length < MINIMUM_KEY_LENGTH || length > MAXIMUM_KEY_LENGTH {
            return Err(BleDeviceError::InvalidKeyLength(length));
        }

        Ok(KeyLength(length))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_length_on_zero_fails() {
        let result = KeyLength::new(0);
        assert_eq!(result, Err(BleDeviceError::InvalidKeyLength(0)))
    }

    #[test]
    fn key_length_below_minimum_fails() {
        const SHORT_KEY_LENGTH: u32 = 6;
        let result = KeyLength::new(SHORT_KEY_LENGTH);
        assert_eq!(
            result,
            Err(BleDeviceError::InvalidKeyLength(SHORT_KEY_LENGTH))
        )
    }

    #[test]
    fn key_length_equals_to_minimum_is_accepted() {
        let result = KeyLength::new(7);
        assert_eq!(result, Ok(KeyLength(7)));
    }

    #[test]
    fn key_length_equals_to_maximum_is_accepted() {
        let result = KeyLength::new(16);
        assert_eq!(result, Ok(KeyLength(16)))
    }

    #[test]
    fn key_length_above_maximum_fails() {
        const LONG_KEY_LENGTH: u32 = 17;
        let result = KeyLength::new(LONG_KEY_LENGTH);
        assert_eq!(
            result,
            Err(BleDeviceError::InvalidKeyLength(LONG_KEY_LENGTH))
        )
    }
}
