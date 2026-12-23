use crate::classic::error::ClassicDeviceError;
use std::fmt;

const LINK_KEY_LENGTH: usize = 16;

#[derive(PartialEq)]
pub struct LinkKey([u8; LINK_KEY_LENGTH]);

impl LinkKey {
    pub fn new(link_key: &[u8]) -> Result<LinkKey, ClassicDeviceError> {
        match link_key.try_into() {
            Ok(key) => Ok(LinkKey(key)),
            Err(_) => Err(ClassicDeviceError::InvalidLinkKeyLength(link_key.len())),
        }
    }
}
impl fmt::Debug for LinkKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LinkKey(<Hidden>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_key_length_shorter_than_16_fails() {
        const SHORT_LINK_KEY_LENGTH: usize = 15;
        let link_key = [55; SHORT_LINK_KEY_LENGTH];
        let result = LinkKey::new(&link_key);
        assert_eq!(
            result,
            Err(ClassicDeviceError::InvalidLinkKeyLength(
                SHORT_LINK_KEY_LENGTH
            ))
        );
    }

    #[test]
    fn link_key_length_longer_than_16_fails() {
        const LONG_LINK_KEY_LENGTH: usize = 17;
        let link_key = [55; LONG_LINK_KEY_LENGTH];
        let result = LinkKey::new(&link_key);
        assert_eq!(
            result,
            Err(ClassicDeviceError::InvalidLinkKeyLength(
                LONG_LINK_KEY_LENGTH
            ))
        );
    }

    #[test]
    fn link_key_length_equals_to_16_is_accepted() {
        const VALID_LINK_KEY_LENGTH: usize = 16;
        let link_key = [55; VALID_LINK_KEY_LENGTH];
        let result = LinkKey::new(&link_key);
        assert_eq!(result, Ok(LinkKey([55; VALID_LINK_KEY_LENGTH])));
    }
}
