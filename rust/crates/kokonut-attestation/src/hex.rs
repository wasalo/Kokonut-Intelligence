use crate::AttestationError;

pub fn decode_hex_bytes(value: &str) -> Result<Vec<u8>, AttestationError> {
    let value = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
        .unwrap_or(value);
    if !value.len().is_multiple_of(2) {
        return Err(AttestationError::InvalidInput(
            "hex value must contain complete bytes".to_owned(),
        ));
    }
    let mut bytes = Vec::with_capacity(value.len() / 2);
    for offset in (0..value.len()).step_by(2) {
        let high = nibble(value.as_bytes()[offset])?;
        let low = nibble(value.as_bytes()[offset + 1])?;
        bytes.push((high << 4) | low);
    }
    Ok(bytes)
}

pub(crate) fn decode_hex<const N: usize>(value: &str) -> Result<[u8; N], AttestationError> {
    let bytes = decode_hex_bytes(value)?;
    if bytes.len() != N {
        return Err(AttestationError::InvalidInput(format!(
            "expected {N} bytes of hex, got {} bytes",
            bytes.len()
        )));
    }
    let mut output = [0_u8; N];
    output.copy_from_slice(&bytes);
    Ok(output)
}

fn nibble(value: u8) -> Result<u8, AttestationError> {
    match value {
        b'0'..=b'9' => Ok(value - b'0'),
        b'a'..=b'f' => Ok(value - b'a' + 10),
        b'A'..=b'F' => Ok(value - b'A' + 10),
        _ => Err(AttestationError::InvalidInput(
            "value is not valid hexadecimal".to_owned(),
        )),
    }
}

pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    output
}

pub(crate) fn encode_hex_prefixed(bytes: &[u8]) -> String {
    format!("0x{}", encode_hex(bytes))
}
