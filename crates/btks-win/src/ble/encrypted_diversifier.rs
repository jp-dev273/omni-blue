use crate::ble::error::BleDeviceError;

#[derive(Debug, PartialEq)]
pub struct EncryptedDiversifier(u16);

impl EncryptedDiversifier {
    pub fn new(ediv: u32) -> Result<EncryptedDiversifier, BleDeviceError> {
        match u16::try_from(ediv) {
            Ok(ediv) => Ok(EncryptedDiversifier(ediv)),
            Err(_) => Err(BleDeviceError::InvalidEncryptedDiversifier(ediv)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypted_diversifier_under_16_bits_is_accepted() {
        const SHORT_ENCRYPTED_DIVERSIFIER: u32 = 65534;

        let result = EncryptedDiversifier::new(SHORT_ENCRYPTED_DIVERSIFIER);

        assert_eq!(
            result,
            Ok(EncryptedDiversifier(SHORT_ENCRYPTED_DIVERSIFIER as u16))
        )
    }

    #[test]
    fn encrypted_diversifier_above_16_bits_fails() {
        const LONG_ENCRYPTED_DIVERSIFIER: u32 = 65536;

        let result = EncryptedDiversifier::new(LONG_ENCRYPTED_DIVERSIFIER);

        assert_eq!(
            result,
            Err(BleDeviceError::InvalidEncryptedDiversifier(
                LONG_ENCRYPTED_DIVERSIFIER
            ))
        )
    }

    #[test]
    fn encrypted_diversifier_of_16_bits_is_accepted() {
        const MAXIMUM_ENCRYPTED_DIVERSIFIER: u32 = 65535;

        let result = EncryptedDiversifier::new(MAXIMUM_ENCRYPTED_DIVERSIFIER);

        assert_eq!(
            result,
            Ok(EncryptedDiversifier(MAXIMUM_ENCRYPTED_DIVERSIFIER as u16))
        )
    }

    #[test]
    fn encrypted_diversifier_on_zero_is_valid() {
        let result = EncryptedDiversifier::new(0);

        assert_eq!(result, Ok(EncryptedDiversifier(0)))
    }
}
