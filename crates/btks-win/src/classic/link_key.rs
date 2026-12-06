use std::fmt;
use crate::classic::error::ClassicDeviceError;

#[derive(PartialEq)]
pub struct LinkKey([u8; 16]);

impl LinkKey {
    pub fn new(link_key: &[u8]) -> Result<LinkKey, ClassicDeviceError> {
        todo!()
    }
}
impl fmt::Debug for LinkKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LinkKey(<Hidden>)")
    }
}