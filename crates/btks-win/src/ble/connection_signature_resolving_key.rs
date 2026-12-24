use crate::ble::error::BleDeviceError;
use std::fmt;
use std::fmt::Formatter;

const CONNECTION_SIGNATURE_RESOLVING_KEY_LENGTH: usize = 16;
#[derive(PartialEq)]
pub struct ConnectionSignatureResolvingKey([u8; CONNECTION_SIGNATURE_RESOLVING_KEY_LENGTH]);

impl ConnectionSignatureResolvingKey {
    pub fn new(csrk: &[u8]) -> Result<ConnectionSignatureResolvingKey, BleDeviceError> {
        match csrk.try_into() {
            Ok(key) => Ok(ConnectionSignatureResolvingKey(key)),
            Err(_) => Err(BleDeviceError::InvalidConnectionSignatureResolvingKeyLength(csrk.len())),
        }
    }
}

impl fmt::Debug for ConnectionSignatureResolvingKey {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectionSignatureResolvingKey(<Hidden>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_signature_resolving_key_shorter_than_16_fails() {
        const SHORT_CONNECTION_SIGNATURE_RESOLVING_KEY_LENGTH: usize = 15;
        let short_connection_signature_resolving_key =
            [55; SHORT_CONNECTION_SIGNATURE_RESOLVING_KEY_LENGTH];

        let result =
            ConnectionSignatureResolvingKey::new(&short_connection_signature_resolving_key);

        assert_eq!(
            result,
            Err(
                BleDeviceError::InvalidConnectionSignatureResolvingKeyLength(
                    SHORT_CONNECTION_SIGNATURE_RESOLVING_KEY_LENGTH
                )
            )
        )
    }

    #[test]
    fn connection_signature_resolving_key_longer_than_16_fails() {
        const LONG_CONNECTION_SIGNATURE_RESOLVING_KEY_LENGTH: usize = 17;
        let longer_connection_signature_resolving_key =
            [55; LONG_CONNECTION_SIGNATURE_RESOLVING_KEY_LENGTH];

        let result =
            ConnectionSignatureResolvingKey::new(&longer_connection_signature_resolving_key);

        assert_eq!(
            result,
            Err(
                BleDeviceError::InvalidConnectionSignatureResolvingKeyLength(
                    LONG_CONNECTION_SIGNATURE_RESOLVING_KEY_LENGTH
                )
            )
        )
    }

    #[test]
    fn connection_signature_resolving_key_of_16_is_accepted() {
        const EXPECTED_CONNECTION_SIGNATURE_KEY_LENGTH: usize = 16;
        let valid_connection_signature_key = [55; EXPECTED_CONNECTION_SIGNATURE_KEY_LENGTH];

        let result = ConnectionSignatureResolvingKey::new(&valid_connection_signature_key).unwrap();

        assert_eq!(
            result,
            ConnectionSignatureResolvingKey(valid_connection_signature_key)
        );
    }

    #[test]
    fn connection_signature_resolving_key_should_not_be_exposed_on_debug() {
        const EXPECTED_CONNECTION_SIGNATURE_KEY_LENGTH: usize = 16;
        let valid_connection_signature_key = [55; EXPECTED_CONNECTION_SIGNATURE_KEY_LENGTH];

        let result = ConnectionSignatureResolvingKey::new(&valid_connection_signature_key).unwrap();

        assert_eq!(
            format!("{:?}", result),
            "ConnectionSignatureResolvingKey(<Hidden>)"
        );
    }
}
