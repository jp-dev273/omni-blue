use crate::classic::error::ClassicDeviceError;

#[derive(Debug, PartialEq)]
pub struct Mac([u8; 6]);

impl Mac {
    pub fn new(mac_address: &str) -> Result<Mac, ClassicDeviceError> {
        todo!()
    }
}