//! Win32 bindings for the native client.

use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null_mut, without_provenance_mut};

use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, NO_ERROR};
use windows_sys::Win32::NetworkManagement::IpHelper::{GetAdaptersInfo, IP_ADAPTER_INFO};
use windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW;
use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_SETMOUSESPEED, SystemParametersInfoW};

pub(super) fn apply_mouse_speed(slider_value: u8) {
    let slider_value = u32::from(slider_value.min(100));
    let system_speed = 1 + ((slider_value * 19 + 50) / 100);
    let encoded_speed = without_provenance_mut::<c_void>(system_speed as usize);
    // SAFETY: SPI_SETMOUSESPEED interprets pvParam as an integer from 1 to 20.
    unsafe { SystemParametersInfoW(SPI_SETMOUSESPEED, 0, encoded_speed, 0) };
}

pub(super) fn adapter_macs() -> (Option<[u8; 6]>, Option<[u8; 6]>) {
    let mut bytes = 0;
    // SAFETY: A null buffer requests the required size, which is written to bytes.
    if unsafe { GetAdaptersInfo(null_mut(), &mut bytes) } != ERROR_BUFFER_OVERFLOW
        || (bytes as usize) < size_of::<IP_ADAPTER_INFO>()
    {
        return (None, None);
    }

    let slots = (bytes as usize).div_ceil(size_of::<IP_ADAPTER_INFO>());
    let mut adapters = vec![IP_ADAPTER_INFO::default(); slots];
    // SAFETY: The aligned buffer has room for the requested byte count.
    if unsafe { GetAdaptersInfo(adapters.as_mut_ptr(), &mut bytes) } != NO_ERROR {
        return (None, None);
    }

    // GetAdaptersInfo preserves the ordering used by the legacy Windows client.
    let first = &adapters[0];
    // SAFETY: On success Next is null or points to another record in adapters.
    let second_mac = unsafe { first.Next.as_ref() }.and_then(adapter_mac);
    (adapter_mac(first).or(second_mac), second_mac)
}

fn adapter_mac(adapter: &IP_ADAPTER_INFO) -> Option<[u8; 6]> {
    if adapter.AddressLength != 6 {
        return None;
    }
    let mac = adapter.Address[..6].try_into().ok()?;
    (mac != [0; 6]).then_some(mac)
}

pub(super) fn system_volume_serial() -> Option<u32> {
    let system_drive = std::env::var("SystemDrive").ok();
    let drive = match system_drive.as_deref().map(str::as_bytes) {
        Some([letter, b':']) if letter.is_ascii_alphabetic() => *letter,
        _ => b'C',
    };
    let root = [u16::from(drive), u16::from(b':'), u16::from(b'\\'), 0];
    let mut serial = 0;
    // SAFETY: root is a NUL-terminated drive root, serial is writable, and the
    // remaining output parameters are optional.
    let success = unsafe {
        GetVolumeInformationW(
            root.as_ptr(),
            null_mut(),
            0,
            &mut serial,
            null_mut(),
            null_mut(),
            null_mut(),
            0,
        )
    };
    (success != 0).then_some(serial)
}
