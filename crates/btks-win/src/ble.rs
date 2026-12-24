use crate::ble::address_type::AddressType;
use crate::ble::connection_signature_resolving_key::ConnectionSignatureResolvingKey;
use crate::ble::encrypted_diversifier::EncryptedDiversifier;
use crate::ble::erand::ERand;
use crate::ble::identity_resolving_key::IdentityResolvingKey;
use crate::ble::key_length::KeyLength;
use crate::ble::long_term_key::LongTermKey;
use crate::common::mac::Mac;

mod address_type;
mod connection_signature_resolving_key;
mod encrypted_diversifier;
mod erand;
mod error;
mod identity_resolving_key;
mod key_length;
mod long_term_key;

pub struct BleDevice {
    mac_address: Mac,
    address_type: AddressType,
    ltk: LongTermKey,
    key_length: KeyLength,
    erand: ERand,
    ediv: EncryptedDiversifier,
    irk: Option<IdentityResolvingKey>,
    csrk: Option<ConnectionSignatureResolvingKey>,
}
