use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::error::{AppError, AppResult};

const FC_READ_HOLDING: u8 = 0x03;
const FC_WRITE_SINGLE: u8 = 0x06;
const FC_WRITE_MULTIPLE: u8 = 0x10;

pub struct ModbusTcpClient {
    host: String,
    port: u16,
    timeout_dur: Duration,
    stream: Option<TcpStream>,
    next_tx_id: u16,
}

impl ModbusTcpClient {
    pub fn new(host: String, port: u16, timeout_ms: u64) -> Self {
        Self {
            host,
            port,
            timeout_dur: Duration::from_millis(timeout_ms.max(200)),
            stream: None,
            next_tx_id: 1,
        }
    }

    pub fn disconnect(&mut self) {
        self.stream = None;
    }

    pub async fn ensure_connected(&mut self) -> AppResult<()> {
        if self.stream.is_some() {
            return Ok(());
        }
        let addr = format!("{}:{}", self.host, self.port);
        let stream = timeout(self.timeout_dur, TcpStream::connect(&addr))
            .await
            .map_err(|_| AppError::Sigen(format!("Modbus TCP connect to {addr} timed out")))?
            .map_err(|e| AppError::Sigen(format!("Modbus TCP connect to {addr} failed: {e}")))?;
        let _ = stream.set_nodelay(true);
        self.stream = Some(stream);
        Ok(())
    }

    fn alloc_tx_id(&mut self) -> u16 {
        let id = self.next_tx_id;
        self.next_tx_id = self.next_tx_id.wrapping_add(1).max(1);
        id
    }

    async fn exchange(&mut self, unit_id: u8, pdu: &[u8]) -> AppResult<Vec<u8>> {
        self.ensure_connected().await?;
        let tx_id = self.alloc_tx_id();
        let mbap_len = (1 + pdu.len()) as u16;
        let mut frame = Vec::with_capacity(7 + pdu.len());
        frame.extend_from_slice(&tx_id.to_be_bytes());
        frame.extend_from_slice(&0u16.to_be_bytes());
        frame.extend_from_slice(&mbap_len.to_be_bytes());
        frame.push(unit_id);
        frame.extend_from_slice(pdu);

        let result = self.exchange_inner(tx_id, unit_id, &frame).await;
        if result.is_err() {
            self.stream = None;
        }
        result
    }

    async fn exchange_inner(&mut self, tx_id: u16, unit_id: u8, frame: &[u8]) -> AppResult<Vec<u8>> {
        let stream = self
            .stream
            .as_mut()
            .ok_or_else(|| AppError::Sigen("Not connected".to_string()))?;

        timeout(self.timeout_dur, stream.write_all(frame))
            .await
            .map_err(|_| AppError::Sigen("Modbus write timed out".to_string()))?
            .map_err(|e| AppError::Sigen(format!("Modbus write error: {e}")))?;

        let mut header = [0u8; 7];
        timeout(self.timeout_dur, stream.read_exact(&mut header))
            .await
            .map_err(|_| AppError::Sigen("Modbus header read timed out".to_string()))?
            .map_err(|e| AppError::Sigen(format!("Modbus header read error: {e}")))?;

        let resp_tx = u16::from_be_bytes([header[0], header[1]]);
        let resp_proto = u16::from_be_bytes([header[2], header[3]]);
        let resp_len = u16::from_be_bytes([header[4], header[5]]);
        let resp_unit = header[6];

        if resp_tx != tx_id {
            return Err(AppError::Sigen(format!(
                "Modbus transaction ID mismatch: expected {tx_id}, got {resp_tx}"
            )));
        }
        if resp_proto != 0 {
            return Err(AppError::Sigen(format!("Unexpected Modbus protocol ID: {resp_proto}")));
        }
        if resp_unit != unit_id {
            return Err(AppError::Sigen(format!(
                "Modbus unit ID mismatch: expected {unit_id}, got {resp_unit}"
            )));
        }
        if resp_len < 2 {
            return Err(AppError::Sigen(format!("Invalid Modbus length: {resp_len}")));
        }

        let mut pdu = vec![0u8; (resp_len - 1) as usize];
        timeout(self.timeout_dur, stream.read_exact(&mut pdu))
            .await
            .map_err(|_| AppError::Sigen("Modbus PDU read timed out".to_string()))?
            .map_err(|e| AppError::Sigen(format!("Modbus PDU read error: {e}")))?;

        Ok(pdu)
    }

    pub async fn read_holding_registers(
        &mut self,
        slave_id: u8,
        address: u16,
        count: u16,
    ) -> AppResult<Vec<u16>> {
        if count == 0 || count > 125 {
            return Err(AppError::Validation(format!(
                "Invalid Modbus register count {count}; expected 1..=125"
            )));
        }
        let mut pdu = Vec::with_capacity(5);
        pdu.push(FC_READ_HOLDING);
        pdu.extend_from_slice(&address.to_be_bytes());
        pdu.extend_from_slice(&count.to_be_bytes());

        let resp = self.exchange(slave_id, &pdu).await?;
        if resp.is_empty() {
            return Err(AppError::Sigen("Empty Modbus response PDU".to_string()));
        }
        if resp[0] == (FC_READ_HOLDING | 0x80) {
            let exc = resp.get(1).copied().unwrap_or(0);
            return Err(AppError::Sigen(format!(
                "Modbus exception reading addr {address} (slave {slave_id}): code 0x{exc:02X}"
            )));
        }
        if resp[0] != FC_READ_HOLDING || resp.len() < 2 {
            return Err(AppError::Sigen(format!(
                "Unexpected Modbus response function 0x{:02X}",
                resp[0]
            )));
        }
        let byte_count = resp[1] as usize;
        if byte_count != (count as usize) * 2 || resp.len() != 2 + byte_count {
            return Err(AppError::Sigen(format!(
                "Unexpected Modbus byte count: expected {}, got {byte_count}",
                count * 2
            )));
        }
        Ok(resp[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect())
    }

    pub async fn write_single_register(
        &mut self,
        slave_id: u8,
        address: u16,
        value: u16,
    ) -> AppResult<()> {
        let mut pdu = Vec::with_capacity(5);
        pdu.push(FC_WRITE_SINGLE);
        pdu.extend_from_slice(&address.to_be_bytes());
        pdu.extend_from_slice(&value.to_be_bytes());

        let resp = self.exchange(slave_id, &pdu).await?;
        if resp.is_empty() {
            return Err(AppError::Sigen("Empty Modbus write response".to_string()));
        }
        if resp[0] == (FC_WRITE_SINGLE | 0x80) {
            let exc = resp.get(1).copied().unwrap_or(0);
            return Err(AppError::Sigen(format!(
                "Modbus exception writing addr {address} (slave {slave_id}): code 0x{exc:02X}"
            )));
        }
        if resp[0] != FC_WRITE_SINGLE {
            return Err(AppError::Sigen(format!(
                "Unexpected Modbus write response function 0x{:02X}",
                resp[0]
            )));
        }
        Ok(())
    }

    pub async fn write_multiple_registers(
        &mut self,
        slave_id: u8,
        address: u16,
        values: &[u16],
    ) -> AppResult<()> {
        if values.is_empty() || values.len() > 123 {
            return Err(AppError::Validation(
                "Invalid register count for write_multiple_registers".to_string(),
            ));
        }
        let mut pdu = Vec::with_capacity(6 + values.len() * 2);
        pdu.push(FC_WRITE_MULTIPLE);
        pdu.extend_from_slice(&address.to_be_bytes());
        pdu.extend_from_slice(&(values.len() as u16).to_be_bytes());
        pdu.push((values.len() * 2) as u8);
        for &v in values {
            pdu.extend_from_slice(&v.to_be_bytes());
        }

        let resp = self.exchange(slave_id, &pdu).await?;
        if resp.is_empty() {
            return Err(AppError::Sigen("Empty Modbus write response".to_string()));
        }
        if resp[0] == (FC_WRITE_MULTIPLE | 0x80) {
            let exc = resp.get(1).copied().unwrap_or(0);
            return Err(AppError::Sigen(format!(
                "Modbus exception writing addr {address} (slave {slave_id}): code 0x{exc:02X}"
            )));
        }
        if resp[0] != FC_WRITE_MULTIPLE {
            return Err(AppError::Sigen(format!(
                "Unexpected Modbus write response function 0x{:02X}",
                resp[0]
            )));
        }
        Ok(())
    }
}
