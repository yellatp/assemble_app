use crate::error::{Error, Result};
use crate::packs::catalog::CatalogPack;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path};
use zip::ZipArchive;

pub const MAX_CATALOG_BYTES: u64 = 2 * 1024 * 1024;
pub const MAX_ARCHIVE_BYTES: u64 = 256 * 1024 * 1024;
pub const MAX_UNPACKED_BYTES: u64 = 512 * 1024 * 1024;

pub fn decode_hex(value: &str) -> Result<Vec<u8>> {
    let value = value.trim();
    if value.len() % 2 != 0 {
        return Err(Error::Pack("hex value has an odd length".to_string()));
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = hex_nibble(pair[0])?;
            let low = hex_nibble(pair[1])?;
            Ok((high << 4) | low)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(bytes)
}

pub fn encode_hex(bytes: impl AsRef<[u8]>) -> String {
    let mut output = String::with_capacity(bytes.as_ref().len() * 2);
    for byte in bytes.as_ref() {
        output.push(char::from_digit((byte >> 4) as u32, 16).unwrap_or('0'));
        output.push(char::from_digit((byte & 0x0f) as u32, 16).unwrap_or('0'));
    }
    output
}

pub fn verify_signature(bytes: &[u8], signature_hex: &str, public_key_hex: &str) -> Result<()> {
    let public_key_bytes = decode_hex(public_key_hex)?;
    let public_key_array: [u8; 32] = public_key_bytes
        .try_into()
        .map_err(|_| Error::Pack("catalog public key must be 32 bytes of hex".to_string()))?;
    let signature_bytes = decode_hex(signature_hex)?;
    let signature_array: [u8; 64] = signature_bytes
        .try_into()
        .map_err(|_| Error::Pack("catalog signature must be 64 bytes of hex".to_string()))?;
    let verifying_key = VerifyingKey::from_bytes(&public_key_array)
        .map_err(|_| Error::Pack("catalog public key is invalid".to_string()))?;
    let signature = Signature::from_bytes(&signature_array);
    verifying_key
        .verify(bytes, &signature)
        .map_err(|_| Error::Pack("catalog signature is invalid".to_string()))
}

pub fn verify_checksum(bytes: &[u8], expected: &str) -> Result<()> {
    let expected = decode_hex(expected)?;
    if expected.len() != 32 {
        return Err(Error::Pack("catalog checksum must be 32 bytes".to_string()));
    }
    let digest = Sha256::digest(bytes);
    if expected.as_slice() != digest.as_slice() {
        return Err(Error::Pack(
            "pack checksum does not match catalog".to_string(),
        ));
    }
    Ok(())
}

pub fn verify_pack_bytes(bytes: &[u8], pack: &CatalogPack) -> Result<()> {
    let actual_size = u64::try_from(bytes.len())
        .map_err(|_| Error::Pack("pack download is too large".to_string()))?;
    if actual_size != pack.size_bytes {
        return Err(Error::Pack(format!(
            "pack {} size does not match catalog: expected {}, received {}",
            pack.id, pack.size_bytes, actual_size
        )));
    }
    if pack.size_bytes > MAX_ARCHIVE_BYTES {
        return Err(Error::Pack(format!(
            "pack {} exceeds the archive size limit",
            pack.id
        )));
    }
    verify_checksum(bytes, &pack.sha256)
}

pub fn compare_versions(left: &str, right: &str) -> Result<Ordering> {
    let left = parse_version(left)?;
    let right = parse_version(right)?;
    Ok(left.cmp(&right))
}

pub fn verify_app_version(app_version: &str, pack: &CatalogPack) -> Result<()> {
    if compare_versions(app_version, &pack.min_app_version)?.is_lt() {
        return Err(Error::Pack(format!(
            "app update required for pack {}: needs app version {} or newer",
            pack.id, pack.min_app_version
        )));
    }
    Ok(())
}

pub fn safe_unpack(bytes: &[u8], destination: &Path) -> Result<()> {
    fs::create_dir_all(destination)?;
    let root = fs::canonicalize(destination)?;
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| Error::Pack(format!("invalid pack archive: {error}")))?;
    if archive
        .decompressed_size()
        .is_some_and(|size| size > u128::from(MAX_UNPACKED_BYTES))
    {
        return Err(Error::Pack(
            "pack archive exceeds the unpack size limit".to_string(),
        ));
    }
    let mut unpacked = 0_u64;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| Error::Pack(format!("cannot read pack archive entry: {error}")))?;
        let name = entry
            .name()
            .map_err(|error| Error::Pack(format!("invalid archive path: {error}")))?
            .into_owned();
        let raw_path = Path::new(&name);
        if raw_path.is_absolute()
            || raw_path.components().any(|component| {
                matches!(
                    component,
                    Component::Prefix(_) | Component::RootDir | Component::ParentDir
                )
            })
        {
            return Err(Error::Pack(format!("unsafe archive path: {name}")));
        }
        if entry.is_symlink() {
            return Err(Error::Pack(format!(
                "symlink entries are not allowed: {name}"
            )));
        }
        let relative = entry
            .enclosed_name()
            .ok_or_else(|| Error::Pack(format!("unsafe archive path: {name}")))?;
        if relative.as_os_str().is_empty() {
            continue;
        }
        if relative.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        }) {
            return Err(Error::Pack(format!("unsafe archive path: {name}")));
        }
        let target = destination.join(relative);
        let parent = target
            .parent()
            .ok_or_else(|| Error::Pack(format!("unsafe archive path: {name}")))?;
        fs::create_dir_all(parent)?;
        let canonical_parent = fs::canonicalize(parent)?;
        if !canonical_parent.starts_with(&root) {
            return Err(Error::Pack(format!("unsafe archive path: {name}")));
        }
        if let Ok(metadata) = fs::symlink_metadata(&target) {
            if metadata.file_type().is_symlink() {
                return Err(Error::Pack(format!("unsafe archive path: {name}")));
            }
        }
        if entry.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        if !entry.is_file() {
            return Err(Error::Pack(format!("unsupported archive entry: {name}")));
        }
        let mut output = File::create(&target)?;
        let mut buffer = [0_u8; 8192];
        loop {
            let read = entry.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            unpacked = unpacked
                .checked_add(read as u64)
                .ok_or_else(|| Error::Pack("pack archive is too large".to_string()))?;
            if unpacked > MAX_UNPACKED_BYTES {
                return Err(Error::Pack(
                    "pack archive exceeds the unpack size limit".to_string(),
                ));
            }
            output.write_all(&buffer[..read])?;
        }
    }
    Ok(())
}

fn hex_nibble(byte: u8) -> Result<u8> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(Error::Pack("invalid hex value".to_string())),
    }
}

fn parse_version(version: &str) -> Result<[u64; 3]> {
    let parts = version.split('.').collect::<Vec<_>>();
    if parts.len() != 3 {
        return Err(Error::Pack(format!("invalid version: {version}")));
    }
    let mut parsed = [0_u64; 3];
    for (index, part) in parts.iter().enumerate() {
        parsed[index] = part
            .parse::<u64>()
            .map_err(|_| Error::Pack(format!("invalid version: {version}")))?;
    }
    Ok(parsed)
}
