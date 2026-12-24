#[derive(Debug, PartialEq)]
pub enum BleDeviceError {
    InvalidKeyLength(u32),
    InvalidLongTermKeyLength(usize),
    InvalidIdentityResolvingKeyLength(usize),
    InvalidConnectionSignatureResolvingKeyLength(usize),
    InvalidEncryptedDiversifier(u32),
}
