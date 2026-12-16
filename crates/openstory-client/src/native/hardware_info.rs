//! Legacy v83 character-selection identifiers for macOS and Windows.
//!
//! The old client sends a MAC string and a derived HWID when selecting a
//! character or handling a PIC. Explicit environment overrides remain
//! available for servers that require configured values.

#[cfg(target_os = "macos")]
use std::process::Command;

#[derive(Debug)]
pub(super) struct HardwareInfo {
    pub(super) macs: String,
    pub(super) hwid: String,
}

pub(super) fn legacy_hardware_info() -> HardwareInfo {
    #[cfg(target_os = "macos")]
    {
        return macos_hardware_info();
    }

    #[cfg(windows)]
    {
        let (primary_mac, packet_mac) = super::windows::adapter_macs();
        let host_serial = super::windows::system_volume_serial().unwrap_or_else(|| {
            std::env::var("COMPUTERNAME")
                .ok()
                .map(|name| fnv1a(name.as_bytes()))
                .unwrap_or(0)
        });
        return format_hardware_info(primary_mac, packet_mac, host_serial);
    }

    #[cfg(not(any(target_os = "macos", windows)))]
    {
        HardwareInfo {
            macs: String::new(),
            hwid: String::new(),
        }
    }
}

#[cfg(target_os = "macos")]
fn macos_hardware_info() -> HardwareInfo {
    let host_uuid = read_host_uuid();
    let host_hash = host_uuid
        .as_deref()
        .map(fnv1a)
        .filter(|hash| *hash != 0)
        .unwrap_or_else(|| {
            Command::new("/bin/hostname")
                .output()
                .ok()
                .filter(|output| output.status.success())
                .map(|output| fnv1a(&output.stdout))
                .unwrap_or(0)
        });

    format_hardware_info(read_primary_mac(), None, host_hash)
}

#[cfg(any(target_os = "macos", windows, test))]
fn format_hardware_info(
    primary_mac: Option<[u8; 6]>,
    packet_mac: Option<[u8; 6]>,
    host_serial: u32,
) -> HardwareInfo {
    let [a, b, c, d] = host_serial.to_be_bytes();
    let primary_mac = primary_mac.unwrap_or([0x02, 0x00, a, b, c, d]);
    let serial = if host_serial == 0 {
        fnv1a(&primary_mac)
    } else {
        host_serial
    };

    HardwareInfo {
        macs: format_hex(&packet_mac.unwrap_or(primary_mac), "-"),
        hwid: format!(
            "{}_{}",
            format_hex(&primary_mac, ""),
            format_hex(&serial.to_le_bytes(), "")
        ),
    }
}

#[cfg(target_os = "macos")]
fn read_primary_mac() -> Option<[u8; 6]> {
    let output = Command::new("/sbin/ifconfig").arg("-a").output().ok()?;
    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut current_interface = "";
    let mut first_mac = None;
    for line in text.lines() {
        if !line.starts_with([' ', '\t'])
            && let Some((interface, _)) = line.split_once(':')
        {
            current_interface = interface.trim();
        }
        if current_interface == "lo0" || !line.trim_start().starts_with("ether ") {
            continue;
        }
        let Some(mac) = parse_mac(line.trim_start().trim_start_matches("ether ")) else {
            continue;
        };
        if current_interface == "en0" {
            return Some(mac);
        }
        first_mac.get_or_insert(mac);
    }
    first_mac
}

#[cfg(target_os = "macos")]
fn read_host_uuid() -> Option<Vec<u8>> {
    let output = Command::new("/usr/sbin/ioreg")
        .args(["-rd1", "-c", "IOPlatformExpertDevice"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let uuid = text
        .lines()
        .find(|line| line.contains("IOPlatformUUID"))?
        .split('"')
        .nth(3)?;
    let bytes = uuid
        .bytes()
        .filter(|byte| *byte != b'-')
        .collect::<Vec<_>>();
    if bytes.len() != 32 {
        return None;
    }
    let mut decoded = Vec::with_capacity(16);
    for pair in bytes.chunks_exact(2) {
        decoded.push((hex_value(pair[0])? << 4) | hex_value(pair[1])?);
    }
    Some(decoded)
}

#[cfg(target_os = "macos")]
fn parse_mac(value: &str) -> Option<[u8; 6]> {
    let bytes = value
        .trim()
        .split(':')
        .map(|part| u8::from_str_radix(part, 16).ok())
        .collect::<Option<Vec<_>>>()?;
    let mac: [u8; 6] = bytes.try_into().ok()?;
    (mac != [0; 6]).then_some(mac)
}

#[cfg(any(target_os = "macos", windows, test))]
fn format_hex(bytes: &[u8], separator: &str) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(separator)
}

#[cfg(any(target_os = "macos", windows, test))]
fn fnv1a(bytes: &[u8]) -> u32 {
    bytes.iter().fold(2_166_136_261_u32, |hash, byte| {
        (hash ^ u32::from(*byte)).wrapping_mul(16_777_619)
    })
}

#[cfg(target_os = "macos")]
fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::format_hardware_info;

    #[test]
    fn formats_legacy_adapter_macs_and_little_endian_serial() {
        let primary = [0x01, 0x23, 0x45, 0x67, 0x89, 0xAB];
        let secondary = [0x0C, 0xDE, 0x80, 0x56, 0x34, 0x12];
        let info = format_hardware_info(Some(primary), Some(secondary), 0x0123_ABCD);
        assert_eq!(info.macs, "0C-DE-80-56-34-12");
        assert_eq!(info.hwid, "0123456789AB_CDAB2301");

        let info = format_hardware_info(Some(primary), None, 0x0123_ABCD);
        assert_eq!(info.macs, "01-23-45-67-89-AB");
        assert_eq!(info.hwid, "0123456789AB_CDAB2301");
    }

    #[test]
    fn falls_back_to_locally_administered_mac() {
        let info = format_hardware_info(None, None, 0x0012_3456);
        assert_eq!(info.macs, "02-00-00-12-34-56");
        assert_eq!(info.hwid, "020000123456_56341200");
    }
}
