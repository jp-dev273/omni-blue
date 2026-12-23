#[derive(Debug, PartialEq)]
pub enum MacError {
    InvalidMacAddressLength(usize),
    InvalidHexCharacterOnMacAddress(char),
}
