#[derive(Debug, PartialEq)]
pub enum ClassicDeviceError {
    InvalidMacAddressLength(usize),
    InvalidHexCharacterOnMacAddress(char),
    InvalidLinkKeyLength(usize),
}