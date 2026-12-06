mod error;
mod mac;
mod link_key;

use crate::classic::error::ClassicDeviceError;
use crate::classic::link_key::LinkKey;
use crate::classic::mac::Mac;

#[derive(Debug, PartialEq)]
pub struct ClassicDevice{
    mac_address: Mac,
    link_key: LinkKey,
}

impl ClassicDevice {
    pub fn parse(mac_address: &str, link_key: &[u8]) -> Result<ClassicDevice, ClassicDeviceError> {
        todo!()
    }
}