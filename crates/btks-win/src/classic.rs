mod error;
mod link_key;

pub use crate::classic::error::ClassicDeviceError;
use crate::classic::link_key::LinkKey;
use crate::common::mac::Mac;

#[derive(Debug, PartialEq)]
pub struct ClassicDevice {
    mac_address: Mac,
    link_key: LinkKey,
}

impl ClassicDevice {
    pub fn parse(mac_address: &str, link_key: &[u8]) -> Result<ClassicDevice, ClassicDeviceError> {
        let mac_address = Mac::new(mac_address)?;
        let link_key = LinkKey::new(link_key)?;
        Ok(ClassicDevice {
            mac_address,
            link_key,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::error::MacError;

    const VALID_MAC_ADDRESS: &str = "b0f00c5ef77c";
    const VALID_LINK_KEY: &[u8] = &[55; 16];
    const SHORT_LINK_KEY: &[u8] = &[55; 15];
    #[test]
    fn valid_mac_address_and_valid_link_key_are_accepted() {
        let mac_address = Mac::new(VALID_MAC_ADDRESS).unwrap();
        let link_key = LinkKey::new(VALID_LINK_KEY).unwrap();

        let result = ClassicDevice::parse(VALID_MAC_ADDRESS, VALID_LINK_KEY);

        assert_eq!(
            result,
            Ok(ClassicDevice {
                mac_address,
                link_key
            })
        );
    }

    #[test]
    fn valid_mac_address_and_short_link_key_fails() {
        let result = ClassicDevice::parse(VALID_MAC_ADDRESS, SHORT_LINK_KEY);

        assert_eq!(result, Err(ClassicDeviceError::InvalidLinkKeyLength(15)));
    }

    #[test]
    fn short_mac_address_and_valid_link_key_fails() {
        const SHORT_MAC_ADDRESS: &str = "b0f00c5ef77";

        let result = ClassicDevice::parse(SHORT_MAC_ADDRESS, VALID_LINK_KEY);

        assert_eq!(
            result,
            Err(ClassicDeviceError::InvalidMacAddress(
                MacError::InvalidMacAddressLength(11)
            ))
        );
    }

    #[test]
    fn invalid_mac_and_invalid_link_key_reports_mac_error_first() {
        const INVALID_MAC_ADDRESS: &str = "CentralIRK";

        let result = ClassicDevice::parse(INVALID_MAC_ADDRESS, SHORT_LINK_KEY);

        assert_eq!(
            result,
            Err(ClassicDeviceError::InvalidMacAddress(
                MacError::InvalidHexCharacterOnMacAddress('n')
            ))
        );
    }
}
