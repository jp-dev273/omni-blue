use crate::common::error::MacError;
#[derive(Debug, PartialEq)]
pub enum ClassicDeviceError {
    InvalidMacAddress(MacError),
    InvalidLinkKeyLength(usize),
}

impl From<MacError> for ClassicDeviceError {
    fn from(error: MacError) -> Self {
        ClassicDeviceError::InvalidMacAddress(error)
    }
}
