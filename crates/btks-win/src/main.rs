use crate::classic::{ClassicDevice, ClassicDeviceError};
use crate::common::error::MacError;

mod ble;
mod classic;
pub mod common;

const BLUETOOTH_KEYS_PATH: &str = "SYSTEM\\CurrentControlSet\\Services\\BTHPORT\\Parameters\\Keys";

fn main() -> windows_registry::Result<()> {
    let devices_keys: windows_registry::Key =
        match windows_registry::LOCAL_MACHINE.open(BLUETOOTH_KEYS_PATH) {
            Ok(key) => key,
            Err(error) => {
                eprintln!("Failed to open Bluetooth keys: {}", error);
                return Err(error);
            }
        };

    let bluetooth_adapters_path = match devices_keys.keys() {
        Ok(keys) => keys,
        Err(error) => {
            eprintln!("Unable to list Bluetooth adapters: {}", error);
            return Err(error);
        }
    };

    for bluetooth_adapter_path in bluetooth_adapters_path {
        println!("Bluetooth Adapter: {}", bluetooth_adapter_path);

        let bluetooth_adapter_key = match devices_keys.open(&bluetooth_adapter_path) {
            Ok(key) => key,
            Err(error) => {
                eprintln!(
                    "Could not open Bluetooth Adapter {}: {}",
                    bluetooth_adapter_path, error
                );
                continue;
            }
        };

        match bluetooth_adapter_key.values() {
            Ok(adapter_values) => {
                for (value_name, value_data) in adapter_values {
                    match ClassicDevice::parse(&value_name, &value_data) {
                        Ok(device) => println!("Classic Device found: {device:?}"),
                        Err(ClassicDeviceError::InvalidMacAddress(
                            MacError::InvalidMacAddressLength(length),
                        )) => println!(
                            "Extra record found as it does not match expected length. Title: {value_name}; Length found: {length}"
                        ),
                        Err(ClassicDeviceError::InvalidMacAddress(
                            MacError::InvalidHexCharacterOnMacAddress(c),
                        )) => println!(
                            "Extra record found as it contains invalid hex characters. Title: {value_name}; Invalid Character: {c}"
                        ),
                        Err(ClassicDeviceError::InvalidLinkKeyLength(length)) => eprintln!(
                            "LinkKey does not match expected length. MAC: {value_name}; found LinkKey length: {length}"
                        ),
                    };
                }
            }
            Err(error) => eprintln!(
                "Could not open Bluetooth Adapter values {}: {}",
                bluetooth_adapter_path, error
            ),
        };

        match bluetooth_adapter_key.keys() {
            Ok(adapter_sub_keys) => {
                for adapter_sub_key_path in adapter_sub_keys {
                    println!("BLE Device key: {}", adapter_sub_key_path);

                    let ble_bluetooth_device_key =
                        match bluetooth_adapter_key.open(&adapter_sub_key_path) {
                            Ok(key) => key,
                            Err(error) => {
                                eprintln!(
                                    "Could not open BLE Device Key {}: {}",
                                    adapter_sub_key_path, error
                                );
                                continue;
                            }
                        };

                    let ble_bluetooth_device_values = match ble_bluetooth_device_key.values() {
                        Ok(values) => values,
                        Err(error) => {
                            eprintln!(
                                "Could not open BLE Bluetooth Device value on {}: {}",
                                adapter_sub_key_path, error
                            );
                            continue;
                        }
                    };

                    for ble_bluetooth_device_value in ble_bluetooth_device_values {
                        let value_name = ble_bluetooth_device_value.0;
                        println!("BLE field: {}", value_name);

                        println!("BLE value: {:?}", ble_bluetooth_device_value.1);
                    }
                }
            }
            Err(error) => eprintln!(
                "Could not access BLE Device Keys on adapter {}: {}",
                bluetooth_adapter_path, error
            ),
        };
    }

    Ok(())
}
