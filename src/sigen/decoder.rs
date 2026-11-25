use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DecodedValue {
    Int(i64),
    Float(f64),
    Text(String),
}

impl DecodedValue {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            DecodedValue::Int(i) => Some(*i as f64),
            DecodedValue::Float(f) => Some(*f),
            DecodedValue::Text(_) => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            DecodedValue::Int(i) => Some(*i),
            DecodedValue::Float(f) => Some(*f as i64),
            DecodedValue::Text(_) => None,
        }
    }

    pub fn to_json(&self) -> Value {
        match self {
            DecodedValue::Int(i) => Value::from(*i),
            DecodedValue::Float(f) => Value::from(*f),
            DecodedValue::Text(s) => Value::from(s.clone()),
        }
    }
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

pub fn decode_registers(registers: &[u16], data_type: &str, gain: f64) -> AppResult<DecodedValue> {
    if registers.is_empty() {
        return Err(AppError::Sigen("Empty register slice".to_string()));
    }
    let mut bytes = Vec::with_capacity(registers.len() * 2);
    for &r in registers {
        bytes.extend_from_slice(&r.to_be_bytes());
    }

    let dtype = data_type.trim().to_ascii_uppercase();
    let dtype = if dtype == "I32" { "S32" } else { dtype.as_str() };

    if dtype == "STRING" {
        let s = String::from_utf8_lossy(&bytes)
            .trim_matches('\0')
            .trim()
            .to_string();
        return Ok(DecodedValue::Text(s));
    }

    let raw_i128: i128 = match dtype {
        "U16" => {
            if bytes.len() < 2 {
                return Err(AppError::Sigen("Insufficient bytes for U16".to_string()));
            }
            u16::from_be_bytes([bytes[0], bytes[1]]) as i128
        }
        "S16" => {
            if bytes.len() < 2 {
                return Err(AppError::Sigen("Insufficient bytes for S16".to_string()));
            }
            i16::from_be_bytes([bytes[0], bytes[1]]) as i128
        }
        "U32" => {
            if bytes.len() < 4 {
                return Err(AppError::Sigen("Insufficient bytes for U32".to_string()));
            }
            u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as i128
        }
        "S32" => {
            if bytes.len() < 4 {
                return Err(AppError::Sigen("Insufficient bytes for S32".to_string()));
            }
            i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as i128
        }
        "U64" => {
            if bytes.len() < 8 {
                return Err(AppError::Sigen("Insufficient bytes for U64".to_string()));
            }
            u64::from_be_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]) as i128
        }
        other => return Err(AppError::Validation(format!("Unsupported data_type: {other}"))),
    };

    if (gain - 1.0).abs() > f64::EPSILON && gain != 0.0 {
        Ok(DecodedValue::Float(round3((raw_i128 as f64) / gain)))
    } else {
        Ok(DecodedValue::Int(raw_i128 as i64))
    }
}

pub fn encode_value(value: &Value, data_type: &str, gain: f64) -> AppResult<Vec<u16>> {
    let dtype = data_type.trim().to_ascii_uppercase();
    let dtype = if dtype == "I32" { "S32" } else { dtype.as_str() };

    if dtype == "STRING" {
        let s = value
            .as_str()
            .map(ToString::to_string)
            .unwrap_or_else(|| value.to_string());
        let mut raw = s.into_bytes();
        if raw.len() % 2 != 0 {
            raw.push(0);
        }
        let regs = raw
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return Ok(regs);
    }

    let num = if let Some(f) = value.as_f64() {
        f
    } else if let Some(i) = value.as_i64() {
        i as f64
    } else if let Some(s) = value.as_str() {
        s.trim()
            .parse::<f64>()
            .map_err(|_| AppError::Validation(format!("Invalid numeric value: {s}")))?
    } else {
        return Err(AppError::Validation("Expected numeric value".to_string()));
    };

    let scaled = if (gain - 1.0).abs() > f64::EPSILON && gain != 0.0 {
        (num * gain).round() as i128
    } else {
        num as i128
    };

    let bytes: Vec<u8> = match dtype {
        "U16" => {
            if !(0..=u16::MAX as i128).contains(&scaled) {
                return Err(AppError::Validation(format!("Value {scaled} out of U16 range")));
            }
            (scaled as u16).to_be_bytes().to_vec()
        }
        "S16" => {
            if !(i16::MIN as i128..=i16::MAX as i128).contains(&scaled) {
                return Err(AppError::Validation(format!("Value {scaled} out of S16 range")));
            }
            (scaled as i16).to_be_bytes().to_vec()
        }
        "U32" => {
            if !(0..=u32::MAX as i128).contains(&scaled) {
                return Err(AppError::Validation(format!("Value {scaled} out of U32 range")));
            }
            (scaled as u32).to_be_bytes().to_vec()
        }
        "S32" => {
            if !(i32::MIN as i128..=i32::MAX as i128).contains(&scaled) {
                return Err(AppError::Validation(format!("Value {scaled} out of S32 range")));
            }
            (scaled as i32).to_be_bytes().to_vec()
        }
        "U64" => {
            if !(0..=u64::MAX as i128).contains(&scaled) {
                return Err(AppError::Validation(format!("Value {scaled} out of U64 range")));
            }
            (scaled as u64).to_be_bytes().to_vec()
        }
        other => return Err(AppError::Validation(format!("Unsupported data_type: {other}"))),
    };

    Ok(bytes
        .chunks_exact(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_u16_gain() {
        let encoded = encode_value(&Value::from(18.9), "U16", 10.0).unwrap();
        assert_eq!(encoded, vec![189]);
        let decoded = decode_registers(&encoded, "U16", 10.0).unwrap();
        assert_eq!(decoded, DecodedValue::Float(18.9));
    }

    #[test]
    fn roundtrip_s32_negative() {
        let encoded = encode_value(&Value::from(-1.25), "S32", 1000.0).unwrap();
        let decoded = decode_registers(&encoded, "S32", 1000.0).unwrap();
        assert_eq!(decoded, DecodedValue::Float(-1.25));
    }

    #[test]
    fn roundtrip_u64() {
        let encoded = encode_value(&Value::from(1234.56), "U64", 100.0).unwrap();
        assert_eq!(encoded.len(), 4);
        let decoded = decode_registers(&encoded, "U64", 100.0).unwrap();
        assert_eq!(decoded, DecodedValue::Float(1234.56));
    }

    #[test]
    fn roundtrip_string() {
        let encoded = encode_value(&Value::from("Sigen 8.0"), "STRING", 1.0).unwrap();
        let decoded = decode_registers(&encoded, "STRING", 1.0).unwrap();
        assert_eq!(decoded, DecodedValue::Text("Sigen 8.0".to_string()));
    }
}
