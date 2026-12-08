use crate::error::AttestationError;
use crate::hex::encode_hex;
use crate::model::EvmAddress;
use crate::schema::keccak256;

pub const EIP1559_TRANSACTION_TYPE: u8 = 2;
pub const MAX_TRANSACTION_DATA_BYTES: usize = 131_072;
pub const MAX_TRANSACTION_GAS_LIMIT: u64 = 10_000_000;
pub const MAX_TRANSACTION_FEE_WEI: u64 = 10_000_000_000_000;

/// The unsigned fields of an EIP-1559 transaction. The access list is empty
/// for the closed EAS `attest` call this crate supports.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Eip1559Transaction {
    chain_id: u64,
    nonce: u64,
    max_priority_fee_per_gas: u64,
    max_fee_per_gas: u64,
    gas_limit: u64,
    destination: EvmAddress,
    value: u64,
    data: Vec<u8>,
}

impl Eip1559Transaction {
    // The eight fields are the EIP-1559 unsigned payload; grouping them into
    // another struct would only move the same argument list.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        chain_id: u64,
        nonce: u64,
        max_priority_fee_per_gas: u64,
        max_fee_per_gas: u64,
        gas_limit: u64,
        destination: EvmAddress,
        value: u64,
        data: Vec<u8>,
    ) -> Result<Self, AttestationError> {
        if chain_id == 0 {
            return Err(invalid("chain_id must be greater than zero"));
        }
        if destination.is_zero() {
            return Err(invalid("transaction destination must not be zero"));
        }
        if gas_limit == 0 || gas_limit > MAX_TRANSACTION_GAS_LIMIT {
            return Err(invalid("gas_limit is outside the allowed range"));
        }
        if max_fee_per_gas == 0 || max_fee_per_gas > MAX_TRANSACTION_FEE_WEI {
            return Err(invalid("max_fee_per_gas is outside the allowed range"));
        }
        if max_priority_fee_per_gas > max_fee_per_gas {
            return Err(invalid(
                "max_priority_fee_per_gas cannot exceed max_fee_per_gas",
            ));
        }
        if data.len() > MAX_TRANSACTION_DATA_BYTES {
            return Err(invalid("transaction data is too large"));
        }
        Ok(Self {
            chain_id,
            nonce,
            max_priority_fee_per_gas,
            max_fee_per_gas,
            gas_limit,
            destination,
            value,
            data,
        })
    }

    pub fn chain_id(&self) -> u64 {
        self.chain_id
    }

    pub fn nonce(&self) -> u64 {
        self.nonce
    }

    pub fn max_priority_fee_per_gas(&self) -> u64 {
        self.max_priority_fee_per_gas
    }

    pub fn max_fee_per_gas(&self) -> u64 {
        self.max_fee_per_gas
    }

    pub fn gas_limit(&self) -> u64 {
        self.gas_limit
    }

    pub fn destination(&self) -> EvmAddress {
        self.destination
    }

    pub fn value(&self) -> u64 {
        self.value
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// `0x02 || rlp([chain_id, nonce, max_priority_fee_per_gas,
    /// max_fee_per_gas, gas_limit, destination, value, data, access_list])`
    pub fn signing_payload(&self) -> Vec<u8> {
        let mut payload = vec![EIP1559_TRANSACTION_TYPE];
        payload.extend(rlp_list(&self.unsigned_fields()));
        payload
    }

    pub fn signing_hash(&self) -> [u8; 32] {
        keccak256(&self.signing_payload())
    }

    /// `0x02 || rlp([...unsigned fields, y_parity, r, s])`
    pub fn signed_payload(
        &self,
        signature: &[u8; 64],
        recovery_id: u8,
    ) -> Result<Vec<u8>, AttestationError> {
        if recovery_id > 1 {
            return Err(invalid("EIP-1559 recovery id must be zero or one"));
        }
        let mut fields = self.unsigned_fields();
        fields.push(rlp_u64(u64::from(recovery_id)));
        fields.push(rlp_bytes(&trim_integer(&signature[..32])));
        fields.push(rlp_bytes(&trim_integer(&signature[32..])));
        let mut payload = vec![EIP1559_TRANSACTION_TYPE];
        payload.extend(rlp_list(&fields));
        Ok(payload)
    }

    pub fn transaction_hash(&self, signed_payload: &[u8]) -> [u8; 32] {
        keccak256(signed_payload)
    }

    fn unsigned_fields(&self) -> Vec<Vec<u8>> {
        vec![
            rlp_u64(self.chain_id),
            rlp_u64(self.nonce),
            rlp_u64(self.max_priority_fee_per_gas),
            rlp_u64(self.max_fee_per_gas),
            rlp_u64(self.gas_limit),
            rlp_bytes(&self.destination.as_bytes()),
            rlp_u64(self.value),
            rlp_bytes(&self.data),
            rlp_list(&[]),
        ]
    }
}

pub fn signature_hex(signature: &[u8; 64]) -> String {
    encode_hex(signature)
}

fn trim_integer(bytes: &[u8]) -> Vec<u8> {
    let first = bytes
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(bytes.len());
    bytes[first..].to_vec()
}

fn rlp_u64(value: u64) -> Vec<u8> {
    if value == 0 {
        return rlp_bytes(&[]);
    }
    let bytes = value.to_be_bytes();
    rlp_bytes(&trim_integer(&bytes))
}

fn rlp_bytes(value: &[u8]) -> Vec<u8> {
    if value.len() == 1 && value[0] < 0x80 {
        return vec![value[0]];
    }
    let mut output = Vec::new();
    if value.len() <= 55 {
        output.push(0x80 + value.len() as u8);
    } else {
        let length = length_bytes(value.len());
        output.push(0xb7 + length.len() as u8);
        output.extend(&length);
    }
    output.extend(value);
    output
}

fn rlp_list(items: &[Vec<u8>]) -> Vec<u8> {
    let payload_len = items.iter().map(Vec::len).sum();
    let mut output = Vec::new();
    if payload_len <= 55 {
        output.push(0xc0 + payload_len as u8);
    } else {
        let length = length_bytes(payload_len);
        output.push(0xf7 + length.len() as u8);
        output.extend(&length);
    }
    for item in items {
        output.extend(item);
    }
    output
}

fn length_bytes(mut value: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    while value > 0 {
        bytes.push((value & 0xff) as u8);
        value >>= 8;
    }
    bytes.reverse();
    bytes
}

fn invalid(message: impl Into<String>) -> AttestationError {
    AttestationError::InvalidInput(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rlp_integer_and_length_edges_are_minimal() {
        assert_eq!(rlp_u64(0), vec![0x80]);
        assert_eq!(rlp_u64(1), vec![0x01]);
        assert_eq!(rlp_u64(127), vec![0x7f]);
        assert_eq!(rlp_u64(128), vec![0x81, 0x80]);
        assert_eq!(rlp_u64(256), vec![0x82, 0x01, 0x00]);
        assert_eq!(rlp_bytes(&[0x80]), vec![0x81, 0x80]);
        assert_eq!(rlp_bytes(&[0x01]), vec![0x01]);
        assert_eq!(rlp_bytes(&[0x02]), vec![0x02]);
        assert_eq!(rlp_list(&[]), vec![0xc0]);
        assert_eq!(rlp_list(&[vec![0x01], vec![0x02]]), vec![0xc2, 0x01, 0x02]);
    }

    #[test]
    fn transaction_validation_is_bounded() {
        let destination = EvmAddress([1_u8; 20]);
        assert!(Eip1559Transaction::new(1, 0, 0, 0, 21_000, destination, 0, vec![]).is_err());
        assert!(Eip1559Transaction::new(1, 0, 2, 1, 21_000, destination, 0, vec![]).is_err());
        assert!(Eip1559Transaction::new(1, 0, 1, 1, 0, destination, 0, vec![]).is_err());
        assert!(
            Eip1559Transaction::new(1, 0, 1, 1, 21_000, EvmAddress([0_u8; 20]), 0, vec![]).is_err()
        );
    }
}
