use crate::classic::error::ClassicDeviceError;

const MAC_ADDRESS_ON_BYTES: usize = 6;
const MAC_ADDRESS_HEXADECIMAL_LENGTH: usize = MAC_ADDRESS_ON_BYTES * 2;
#[derive(Debug, PartialEq)]
pub struct Mac([u8; MAC_ADDRESS_ON_BYTES]);

impl Mac {
    pub fn new(mac_address: &str) -> Result<Mac, ClassicDeviceError> {
        let mac_address_without_prefix = mac_address.strip_prefix("0x").unwrap_or(mac_address);

        for c in mac_address_without_prefix.chars() {
            if !c.is_ascii_hexdigit() {
                return Err(ClassicDeviceError::InvalidHexCharacterOnMacAddress(c));
            }
        }

        let mac_address_length = mac_address_without_prefix.len();

        if mac_address_length != MAC_ADDRESS_HEXADECIMAL_LENGTH {
            return Err(ClassicDeviceError::InvalidMacAddressLength(
                mac_address_length,
            ));
        }

        Ok(convert(mac_address_without_prefix))
    }
}

/// It only accepts text already
/// validated by `new`
fn convert(mac_address: &str) -> Mac {
    let mut bytes = [0; MAC_ADDRESS_ON_BYTES];

    for index in 0..MAC_ADDRESS_ON_BYTES {
        let pair = &mac_address[index * 2..index * 2 + 2];
        bytes[index] = u8::from_str_radix(pair, 16)
            .expect("Validated pair on `new` function as Hexadecimal ASCII characters");
    }
    Mac(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_LOWERCASE_MAC_ADDRESS: &str = "b0f00c5ef77c";
    const VALID_MAC_ADDRESS_ON_BYTES: [u8; 6] = [0xB0, 0xF0, 0x0C, 0x5E, 0xF7, 0x7C];

    #[test]
    fn mac_address_length_shorter_than_12_chars_fails() {
        const SHORT_MAC_ADDRESS_LENGTH: usize = 11;
        const SHORT_MAC_ADDRESS: &str = "a4c1385b2f1";

        let result = Mac::new(SHORT_MAC_ADDRESS);

        assert_eq!(
            result,
            Err(ClassicDeviceError::InvalidMacAddressLength(
                SHORT_MAC_ADDRESS_LENGTH
            ))
        )
    }

    #[test]
    fn mac_address_length_longer_than_12_chars_fails() {
        const LONG_MAC_ADDRESS_LENGTH: usize = 13;
        const LONG_MAC_ADDRESS: &str = "a4c1385b2f10a";

        let result = Mac::new(LONG_MAC_ADDRESS);

        assert_eq!(
            result,
            Err(ClassicDeviceError::InvalidMacAddressLength(
                LONG_MAC_ADDRESS_LENGTH
            ))
        )
    }

    #[test]
    fn mac_address_with_non_hexadecimal_character_fails() {
        const NON_HEXADECIMAL_CHARACTER: char = 'Z';
        const INVALID_MAC_ADDRESS: &str = "AABBCCDDEEZZ";

        let result = Mac::new(INVALID_MAC_ADDRESS);

        assert_eq!(
            result,
            Err(ClassicDeviceError::InvalidHexCharacterOnMacAddress(
                NON_HEXADECIMAL_CHARACTER
            ))
        )
    }

    #[test]
    fn mac_address_on_uppercase_is_accepted() {
        const VALID_UPPERCASE_MAC_ADDRESS: &str = "B0F00C5EF77C";

        let result = Mac::new(VALID_UPPERCASE_MAC_ADDRESS);

        assert_eq!(result, Ok(Mac(VALID_MAC_ADDRESS_ON_BYTES)));
    }

    #[test]
    fn mac_address_on_lowercase_is_accepted() {
        let result = Mac::new(VALID_LOWERCASE_MAC_ADDRESS);

        assert_eq!(result, Ok(Mac(VALID_MAC_ADDRESS_ON_BYTES)));
    }

    #[test]
    fn mac_address_with_0x_prefix_is_accepted() {
        const VALID_MAC_ADDRESS_WITH_HEXADECIMAL_PREFIX: &str = "0xb0f00c5ef77c";

        let result = Mac::new(VALID_MAC_ADDRESS_WITH_HEXADECIMAL_PREFIX);

        assert_eq!(result, Ok(Mac(VALID_MAC_ADDRESS_ON_BYTES)));
    }

    #[test]
    fn mac_address_with_0x_prefix_and_short_length_fails() {
        const SHORT_MAC_ADDRESS_WITH_HEXADECIMAL_PREFIX: &str = "0xAABBCCDDEE";

        let result = Mac::new(SHORT_MAC_ADDRESS_WITH_HEXADECIMAL_PREFIX);

        assert_eq!(result, Err(ClassicDeviceError::InvalidMacAddressLength(10)));
    }

    #[test]
    fn mac_address_with_non_ascii_character_fails() {
        const INVALID_MAC_ADDRESS: &str = "AABBCCDDEEé";

        let result = Mac::new(INVALID_MAC_ADDRESS);

        assert_eq!(
            result,
            Err(ClassicDeviceError::InvalidHexCharacterOnMacAddress('é'))
        );
    }
}
