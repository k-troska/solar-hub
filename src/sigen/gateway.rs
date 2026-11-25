use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, RwLock};
use tracing::warn;

use crate::config::SigenConfig;
use crate::error::{AppError, AppResult};
use crate::sigen::constants::{
    ems_work_mode_name, grid_status_name, parse_ess_alarms, parse_gateway_alarms,
    parse_pcs_alarms_1, parse_pcs_alarms_2, remote_ems_control_mode_name, running_state_name,
    AlarmFlag, DANGEROUS_REGISTERS,
};
use crate::sigen::decoder::{decode_registers, encode_value, DecodedValue};
use crate::sigen::modbus::ModbusTcpClient;
use crate::sigen::registry::{RegisterCatalog, RegisterDef};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigenHealth {
    pub enabled: bool,
    pub status: String,
    pub host: String,
    pub port: u16,
    pub allow_writes: bool,
    pub allow_dangerous_writes: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub model: Option<String>,
    pub serial_number: Option<String>,
    pub firmware_version: Option<String>,
    pub rated_power_kw: Option<f64>,
    pub battery_pack_count: Option<i64>,
    pub pv_string_count: Option<i64>,
    pub mppt_count: Option<i64>,
    pub modbus_host: String,
    pub modbus_port: u16,
    pub plant_slave_id: u8,
    pub inverter_slave_id: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowersTelemetry {
    pub photovoltaic_power_kw: Option<f64>,
    pub battery_power_kw: Option<f64>,
    pub grid_power_kw: Option<f64>,
    pub plant_power_kw: Option<f64>,
    pub house_load_kw: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryTelemetry {
    pub soc_percent: Option<f64>,
    pub soh_percent: Option<f64>,
    pub rated_capacity_kwh: Option<f64>,
    pub available_discharge_kwh: Option<f64>,
    pub available_charge_kwh: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcGridTelemetry {
    pub frequency_hz: Option<f64>,
    pub phase_a_v: Option<f64>,
    pub phase_b_v: Option<f64>,
    pub phase_c_v: Option<f64>,
    pub phase_a_a: Option<f64>,
    pub phase_b_a: Option<f64>,
    pub phase_c_a: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvStringsTelemetry {
    pub pv1_v: Option<f64>,
    pub pv1_a: Option<f64>,
    pub pv2_v: Option<f64>,
    pub pv2_a: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergyCumulativeTelemetry {
    pub pv_total_generation_kwh: Option<f64>,
    pub total_load_daily_kwh: Option<f64>,
    pub total_load_cumulative_kwh: Option<f64>,
    pub total_grid_imported_kwh: Option<f64>,
    pub total_grid_exported_kwh: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergyDailyTelemetry {
    pub pv_daily_generation_kwh: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemperaturesTelemetry {
    pub pcs_internal_temp_c: Option<f64>,
    pub battery_avg_temp_c: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeTelemetry {
    pub timestamp: f64,
    pub plant_state: String,
    pub grid_status: String,
    pub ems_work_mode: String,
    pub powers: PowersTelemetry,
    pub battery: BatteryTelemetry,
    pub ac_grid: AcGridTelemetry,
    pub pv_strings: PvStringsTelemetry,
    pub energy_cumulative: EnergyCumulativeTelemetry,
    pub energy_daily: EnergyDailyTelemetry,
    pub temperatures: TemperaturesTelemetry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmsResponse {
    pub pcs_alarms_1: Vec<AlarmFlag>,
    pub pcs_alarms_2: Vec<AlarmFlag>,
    pub ess_alarms: Vec<AlarmFlag>,
    pub gateway_alarms: Vec<AlarmFlag>,
    pub has_alarms: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmsSettings {
    pub allow_writes: bool,
    pub ems_work_mode: String,
    pub remote_ems_enable: Option<i64>,
    pub remote_ems_control_mode: Option<String>,
    pub backup_soc_percent: Option<f64>,
    pub charge_cutoff_soc_percent: Option<f64>,
    pub discharge_cutoff_soc_percent: Option<f64>,
    pub ess_max_charging_limit_kw: Option<f64>,
    pub ess_max_discharging_limit_kw: Option<f64>,
    pub pv_max_power_limit_kw: Option<f64>,
    pub grid_max_export_limit_kw: Option<f64>,
    pub grid_max_import_limit_kw: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SocControlRequest {
    pub backup_soc_percent: Option<f64>,
    pub charge_cutoff_soc_percent: Option<f64>,
    pub discharge_cutoff_soc_percent: Option<f64>,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EmsControlRequest {
    pub remote_ems_enable: Option<bool>,
    pub remote_ems_control_mode: Option<u16>,
    pub ess_max_charging_limit_kw: Option<f64>,
    pub ess_max_discharging_limit_kw: Option<f64>,
    pub grid_max_export_limit_kw: Option<f64>,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegisterWriteRequest {
    pub address: Option<u16>,
    pub identifier: Option<String>,
    pub value: Value,
    pub slave_id: Option<u8>,
    pub data_type: Option<String>,
    pub gain: Option<f64>,
    #[serde(default)]
    pub dry_run: bool,
}

pub struct SigenGateway {
    pub config: SigenConfig,
    pub catalog: Arc<RegisterCatalog>,
    client: Mutex<ModbusTcpClient>,
    telemetry_cache: RwLock<Option<(Instant, RealtimeTelemetry)>>,
}

impl SigenGateway {
    pub fn new(config: SigenConfig, catalog: Arc<RegisterCatalog>) -> Self {
        let client = ModbusTcpClient::new(config.host.clone(), config.port, config.timeout_ms);
        Self {
            config,
            catalog,
            client: Mutex::new(client),
            telemetry_cache: RwLock::new(None),
        }
    }

    fn ensure_enabled(&self) -> AppResult<()> {
        if !self.config.enabled {
            return Err(AppError::Sigen("Sigen integration is disabled".to_string()));
        }
        Ok(())
    }

    fn ensure_writes_allowed(&self) -> AppResult<()> {
        if !self.config.allow_writes {
            return Err(AppError::WritesDisabled);
        }
        Ok(())
    }

    async fn read_raw_locked(
        &self,
        client: &mut ModbusTcpClient,
        address: u16,
        qty: u16,
        slave_id: u8,
        data_type: &str,
        gain: f64,
    ) -> AppResult<DecodedValue> {
        let regs = client.read_holding_registers(slave_id, address, qty).await?;
        if self.config.inter_frame_delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(self.config.inter_frame_delay_ms)).await;
        }
        decode_registers(&regs, data_type, gain)
    }

    async fn read_opt_f64(
        &self,
        client: &mut ModbusTcpClient,
        address: u16,
        qty: u16,
        slave_id: u8,
        data_type: &str,
        gain: f64,
    ) -> Option<f64> {
        self.read_raw_locked(client, address, qty, slave_id, data_type, gain)
            .await
            .ok()
            .and_then(|v| v.as_f64())
    }

    async fn read_opt_i64(
        &self,
        client: &mut ModbusTcpClient,
        address: u16,
        qty: u16,
        slave_id: u8,
        data_type: &str,
        gain: f64,
    ) -> Option<i64> {
        self.read_raw_locked(client, address, qty, slave_id, data_type, gain)
            .await
            .ok()
            .and_then(|v| v.as_i64())
    }

    async fn read_opt_str(
        &self,
        client: &mut ModbusTcpClient,
        address: u16,
        qty: u16,
        slave_id: u8,
    ) -> Option<String> {
        self.read_raw_locked(client, address, qty, slave_id, "STRING", 1.0)
            .await
            .ok()
            .and_then(|v| match v {
                DecodedValue::Text(s) => Some(s),
                _ => None,
            })
    }

    pub async fn health(&self) -> SigenHealth {
        if !self.config.enabled {
            return SigenHealth {
                enabled: false,
                status: "disabled".to_string(),
                host: self.config.host.clone(),
                port: self.config.port,
                allow_writes: self.config.allow_writes,
                allow_dangerous_writes: self.config.allow_dangerous_writes,
                error: None,
            };
        }
        let mut client = self.client.lock().await;
        match client.ensure_connected().await {
            Ok(()) => SigenHealth {
                enabled: true,
                status: "online".to_string(),
                host: self.config.host.clone(),
                port: self.config.port,
                allow_writes: self.config.allow_writes,
                allow_dangerous_writes: self.config.allow_dangerous_writes,
                error: None,
            },
            Err(e) => SigenHealth {
                enabled: true,
                status: "offline".to_string(),
                host: self.config.host.clone(),
                port: self.config.port,
                allow_writes: self.config.allow_writes,
                allow_dangerous_writes: self.config.allow_dangerous_writes,
                error: Some(e.to_string()),
            },
        }
    }

    pub async fn get_daily_pv_kwh(&self) -> AppResult<f64> {
        self.ensure_enabled()?;
        let mut client = self.client.lock().await;
        let inv = self.config.inverter_slave_id;
        let val = self
            .read_raw_locked(&mut client, 31509, 2, inv, "U32", 100.0)
            .await?;
        val.as_f64()
            .ok_or_else(|| AppError::Sigen("Unexpected non-numeric value for 31509".to_string()))
    }

    pub async fn get_device_info(&self) -> AppResult<DeviceInfo> {
        self.ensure_enabled()?;
        let mut client = self.client.lock().await;
        let inv = self.config.inverter_slave_id;
        // Probe first register to fail fast if unreachable
        let model = self
            .read_raw_locked(&mut client, 30500, 15, inv, "STRING", 1.0)
            .await
            .map(|v| match v {
                DecodedValue::Text(s) => Some(s),
                _ => None,
            })?;
        Ok(DeviceInfo {
            model,
            serial_number: self.read_opt_str(&mut client, 30515, 10, inv).await,
            firmware_version: self.read_opt_str(&mut client, 30525, 15, inv).await,
            rated_power_kw: self.read_opt_f64(&mut client, 30540, 2, inv, "U32", 1000.0).await,
            battery_pack_count: self.read_opt_i64(&mut client, 31024, 1, inv, "U16", 1.0).await,
            pv_string_count: self.read_opt_i64(&mut client, 31025, 1, inv, "U16", 1.0).await,
            mppt_count: self.read_opt_i64(&mut client, 31026, 1, inv, "U16", 1.0).await,
            modbus_host: self.config.host.clone(),
            modbus_port: self.config.port,
            plant_slave_id: self.config.plant_slave_id,
            inverter_slave_id: inv,
        })
    }

    pub async fn get_realtime_telemetry(&self, fresh: bool) -> AppResult<RealtimeTelemetry> {
        self.ensure_enabled()?;
        if !fresh && self.config.cache_ttl_secs > 0 {
            let guard = self.telemetry_cache.read().await;
            if let Some((ts, ref cached)) = *guard {
                if ts.elapsed() < Duration::from_secs(self.config.cache_ttl_secs) {
                    return Ok(cached.clone());
                }
            }
        }

        let mut client = self.client.lock().await;
        let plant = self.config.plant_slave_id;
        let inv = self.config.inverter_slave_id;

        // First read fails fast if inverter is offline
        let ess_soc = self
            .read_raw_locked(&mut client, 30014, 1, plant, "U16", 10.0)
            .await?
            .as_f64();

        let pv_power = self.read_opt_f64(&mut client, 30035, 2, plant, "S32", 1000.0).await;
        let ess_power = self.read_opt_f64(&mut client, 30037, 2, plant, "S32", 1000.0).await;
        let grid_power = self.read_opt_f64(&mut client, 30005, 2, plant, "S32", 1000.0).await;
        let plant_power = self.read_opt_f64(&mut client, 30031, 2, plant, "S32", 1000.0).await;
        let grid_status_val = self.read_opt_i64(&mut client, 30009, 1, plant, "U16", 1.0).await;
        let ems_mode_val = self.read_opt_i64(&mut client, 30003, 1, plant, "U16", 1.0).await;
        let running_state_val = self.read_opt_i64(&mut client, 30051, 1, plant, "U16", 1.0).await;

        let pv_total_gen = self.read_opt_f64(&mut client, 30088, 4, plant, "U64", 100.0).await;
        let total_load_daily = self.read_opt_f64(&mut client, 30092, 2, plant, "U32", 100.0).await;
        let total_load_cum = self.read_opt_f64(&mut client, 30094, 4, plant, "U64", 100.0).await;
        let total_imported = self.read_opt_f64(&mut client, 30216, 4, plant, "U64", 100.0).await;
        let total_exported = self.read_opt_f64(&mut client, 30220, 4, plant, "U64", 100.0).await;
        let soh = self.read_opt_f64(&mut client, 30087, 1, plant, "U16", 10.0).await;
        let rated_cap = self.read_opt_f64(&mut client, 30083, 2, plant, "U32", 100.0).await;
        let avail_disch = self.read_opt_f64(&mut client, 30066, 2, plant, "U32", 100.0).await;
        let avail_chg = self.read_opt_f64(&mut client, 30064, 2, plant, "U32", 100.0).await;

        let pv_daily_gen = self.read_opt_f64(&mut client, 31509, 2, inv, "U32", 100.0).await;
        let grid_freq = self.read_opt_f64(&mut client, 31002, 1, inv, "U16", 100.0).await;
        let pcs_temp = self.read_opt_f64(&mut client, 31003, 1, inv, "S16", 10.0).await;
        let batt_temp = self.read_opt_f64(&mut client, 30603, 1, inv, "S16", 10.0).await;

        let u_a = self.read_opt_f64(&mut client, 31011, 2, inv, "U32", 100.0).await;
        let u_b = self.read_opt_f64(&mut client, 31013, 2, inv, "U32", 100.0).await;
        let u_c = self.read_opt_f64(&mut client, 31015, 2, inv, "U32", 100.0).await;
        let i_a = self.read_opt_f64(&mut client, 31017, 2, inv, "S32", 100.0).await;
        let i_b = self.read_opt_f64(&mut client, 31019, 2, inv, "S32", 100.0).await;
        let i_c = self.read_opt_f64(&mut client, 31021, 2, inv, "S32", 100.0).await;

        let pv1_v = self.read_opt_f64(&mut client, 31027, 1, inv, "S16", 10.0).await;
        let pv1_a = self.read_opt_f64(&mut client, 31028, 1, inv, "S16", 100.0).await;
        let pv2_v = self.read_opt_f64(&mut client, 31029, 1, inv, "S16", 10.0).await;
        let pv2_a = self.read_opt_f64(&mut client, 31030, 1, inv, "S16", 100.0).await;

        let house_load_kw = match (pv_power, ess_power, grid_power) {
            (Some(pv), Some(batt), Some(grid)) => {
                Some(((pv - batt + grid) * 1000.0).round() / 1000.0)
            }
            _ => None,
        };

        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);

        let telemetry = RealtimeTelemetry {
            timestamp: now_secs,
            plant_state: running_state_val
                .map(running_state_name)
                .unwrap_or_else(|| "Unknown".to_string()),
            grid_status: grid_status_val
                .map(grid_status_name)
                .unwrap_or_else(|| "Unknown".to_string()),
            ems_work_mode: ems_mode_val
                .map(ems_work_mode_name)
                .unwrap_or_else(|| "Unknown".to_string()),
            powers: PowersTelemetry {
                photovoltaic_power_kw: pv_power,
                battery_power_kw: ess_power,
                grid_power_kw: grid_power,
                plant_power_kw: plant_power,
                house_load_kw,
            },
            battery: BatteryTelemetry {
                soc_percent: ess_soc,
                soh_percent: soh,
                rated_capacity_kwh: rated_cap,
                available_discharge_kwh: avail_disch,
                available_charge_kwh: avail_chg,
            },
            ac_grid: AcGridTelemetry {
                frequency_hz: grid_freq,
                phase_a_v: u_a,
                phase_b_v: u_b,
                phase_c_v: u_c,
                phase_a_a: i_a,
                phase_b_a: i_b,
                phase_c_a: i_c,
            },
            pv_strings: PvStringsTelemetry {
                pv1_v,
                pv1_a,
                pv2_v,
                pv2_a,
            },
            energy_cumulative: EnergyCumulativeTelemetry {
                pv_total_generation_kwh: pv_total_gen,
                total_load_daily_kwh: total_load_daily,
                total_load_cumulative_kwh: total_load_cum,
                total_grid_imported_kwh: total_imported,
                total_grid_exported_kwh: total_exported,
            },
            energy_daily: EnergyDailyTelemetry {
                pv_daily_generation_kwh: pv_daily_gen,
            },
            temperatures: TemperaturesTelemetry {
                pcs_internal_temp_c: pcs_temp,
                battery_avg_temp_c: batt_temp,
            },
        };

        if self.config.cache_ttl_secs > 0 {
            let mut guard = self.telemetry_cache.write().await;
            *guard = Some((Instant::now(), telemetry.clone()));
        }
        Ok(telemetry)
    }

    pub async fn get_alarms(&self) -> AppResult<AlarmsResponse> {
        self.ensure_enabled()?;
        let mut client = self.client.lock().await;
        let plant = self.config.plant_slave_id;
        let inv = self.config.inverter_slave_id;

        let g_alm1 = self
            .read_raw_locked(&mut client, 30027, 1, plant, "U16", 1.0)
            .await?
            .as_i64()
            .unwrap_or(0) as u16;
        let g_alm2 = self.read_opt_i64(&mut client, 30028, 1, plant, "U16", 1.0).await.unwrap_or(0) as u16;
        let g_alm3 = self.read_opt_i64(&mut client, 30029, 1, plant, "U16", 1.0).await.unwrap_or(0) as u16;
        let g_alm4 = self.read_opt_i64(&mut client, 30030, 1, plant, "U16", 1.0).await.unwrap_or(0) as u16;
        let g_alm5 = self.read_opt_i64(&mut client, 30072, 1, plant, "U16", 1.0).await.unwrap_or(0) as u16;

        let i_alm1 = self.read_opt_i64(&mut client, 30605, 1, inv, "U16", 1.0).await.unwrap_or(0) as u16;
        let i_alm2 = self.read_opt_i64(&mut client, 30606, 1, inv, "U16", 1.0).await.unwrap_or(0) as u16;
        let i_alm3 = self.read_opt_i64(&mut client, 30607, 1, inv, "U16", 1.0).await.unwrap_or(0) as u16;
        let i_alm4 = self.read_opt_i64(&mut client, 30608, 1, inv, "U16", 1.0).await.unwrap_or(0) as u16;
        let i_alm5 = self.read_opt_i64(&mut client, 30609, 1, inv, "U16", 1.0).await.unwrap_or(0) as u16;

        let has_alarms = (g_alm1 | g_alm2 | g_alm3 | g_alm4 | g_alm5 | i_alm1 | i_alm2 | i_alm3 | i_alm4 | i_alm5) != 0;
        Ok(AlarmsResponse {
            pcs_alarms_1: parse_pcs_alarms_1(if i_alm1 != 0 { i_alm1 } else { g_alm1 }),
            pcs_alarms_2: parse_pcs_alarms_2(if i_alm2 != 0 { i_alm2 } else { g_alm2 }),
            ess_alarms: parse_ess_alarms(if i_alm3 != 0 { i_alm3 } else { g_alm3 }),
            gateway_alarms: parse_gateway_alarms(if i_alm4 != 0 { i_alm4 } else { g_alm4 }),
            has_alarms,
        })
    }

    pub async fn get_ems_settings(&self) -> AppResult<EmsSettings> {
        self.ensure_enabled()?;
        let mut client = self.client.lock().await;
        let plant = self.config.plant_slave_id;

        let ems_mode_val = self
            .read_raw_locked(&mut client, 30003, 1, plant, "U16", 1.0)
            .await?
            .as_i64();
        let remote_enable = self.read_opt_i64(&mut client, 40029, 1, plant, "U16", 1.0).await;
        let remote_mode = self.read_opt_i64(&mut client, 40031, 1, plant, "U16", 1.0).await;

        Ok(EmsSettings {
            allow_writes: self.config.allow_writes,
            ems_work_mode: ems_mode_val
                .map(ems_work_mode_name)
                .unwrap_or_else(|| "Unknown".to_string()),
            remote_ems_enable: remote_enable,
            remote_ems_control_mode: remote_mode.map(remote_ems_control_mode_name),
            backup_soc_percent: self.read_opt_f64(&mut client, 40046, 1, plant, "U16", 10.0).await,
            charge_cutoff_soc_percent: self.read_opt_f64(&mut client, 40047, 1, plant, "U16", 10.0).await,
            discharge_cutoff_soc_percent: self.read_opt_f64(&mut client, 40048, 1, plant, "U16", 10.0).await,
            ess_max_charging_limit_kw: self.read_opt_f64(&mut client, 40032, 2, plant, "U32", 1000.0).await,
            ess_max_discharging_limit_kw: self.read_opt_f64(&mut client, 40034, 2, plant, "U32", 1000.0).await,
            pv_max_power_limit_kw: self.read_opt_f64(&mut client, 40036, 2, plant, "U32", 1000.0).await,
            grid_max_export_limit_kw: self.read_opt_f64(&mut client, 40038, 2, plant, "U32", 1000.0).await,
            grid_max_import_limit_kw: self.read_opt_f64(&mut client, 40040, 2, plant, "U32", 1000.0).await,
        })
    }

    pub async fn read_register_by_identifier(&self, identifier: &str) -> AppResult<Value> {
        self.ensure_enabled()?;
        let reg = self
            .catalog
            .get_by_identifier(identifier)
            .ok_or_else(|| AppError::NotFound(format!("Unknown register identifier: {identifier}")))?
            .clone();
        if reg.data_type == "N/A" || reg.perm == "WO" {
            return Err(AppError::Validation(format!(
                "Register '{}' (addr {}) is not readable (perm={}, type={})",
                reg.identifier, reg.address, reg.perm, reg.data_type
            )));
        }
        let mut client = self.client.lock().await;
        let val = self
            .read_raw_locked(
                &mut client,
                reg.address,
                reg.qty,
                reg.default_slave,
                &reg.data_type,
                reg.gain,
            )
            .await?;
        Ok(json!({
            "identifier": reg.identifier,
            "name": reg.name,
            "address": reg.address,
            "qty": reg.qty,
            "slave_id": reg.default_slave,
            "data_type": reg.data_type,
            "gain": reg.gain,
            "unit": reg.unit,
            "value": val.to_json(),
        }))
    }

    pub async fn read_register_raw(
        &self,
        address: u16,
        qty: u16,
        slave_id: u8,
        data_type: &str,
        gain: f64,
    ) -> AppResult<Value> {
        self.ensure_enabled()?;
        let mut client = self.client.lock().await;
        let val = self
            .read_raw_locked(&mut client, address, qty, slave_id, data_type, gain)
            .await?;
        let meta = self.catalog.get_by_slave_address(slave_id, address);
        Ok(json!({
            "address": address,
            "qty": qty,
            "slave_id": slave_id,
            "data_type": data_type,
            "gain": gain,
            "identifier": meta.map(|m| m.identifier.as_str()),
            "name": meta.map(|m| m.name.as_str()),
            "unit": meta.map(|m| m.unit.as_str()),
            "value": val.to_json(),
        }))
    }

    pub async fn read_category(&self, category: &str) -> AppResult<BTreeMap<String, Value>> {
        self.ensure_enabled()?;
        let regs = self
            .catalog
            .by_category
            .get(category)
            .ok_or_else(|| AppError::NotFound(format!("Unknown register category: {category}")))?
            .clone();

        let mut client = self.client.lock().await;
        let mut out = BTreeMap::new();
        for reg in regs {
            if reg.perm == "WO" || reg.data_type == "N/A" {
                continue;
            }
            if let Ok(val) = self
                .read_raw_locked(
                    &mut client,
                    reg.address,
                    reg.qty,
                    reg.default_slave,
                    &reg.data_type,
                    reg.gain,
                )
                .await
            {
                out.insert(
                    reg.identifier.clone(),
                    json!({
                        "address": reg.address,
                        "slave_id": reg.default_slave,
                        "name": reg.name,
                        "perm": reg.perm,
                        "value": val.to_json(),
                        "unit": reg.unit,
                        "comment": reg.comment,
                    }),
                );
            }
        }
        Ok(out)
    }

    pub async fn gather_all_data(&self) -> AppResult<Value> {
        let device_info = self.get_device_info().await?;
        let telemetry = self.get_realtime_telemetry(true).await?;
        let alarms = self.get_alarms().await?;
        let plant_registers = self.read_category("plant_running_info").await?;
        let inverter_registers = self.read_category("inverter_running_info").await?;
        Ok(json!({
            "device_info": device_info,
            "telemetry": telemetry,
            "alarms": alarms,
            "plant_registers": plant_registers,
            "inverter_registers": inverter_registers,
        }))
    }

    async fn execute_write_locked(
        &self,
        client: &mut ModbusTcpClient,
        address: u16,
        slave_id: u8,
        data_type: &str,
        gain: f64,
        value: &Value,
        dry_run: bool,
    ) -> AppResult<Value> {
        self.ensure_enabled()?;
        self.ensure_writes_allowed()?;

        if DANGEROUS_REGISTERS.contains(&address) && !self.config.allow_dangerous_writes {
            return Err(AppError::DangerousWriteBlocked(address));
        }

        if let Some(reg) = self.catalog.get_by_slave_address(slave_id, address) {
            if reg.perm == "RO" {
                return Err(AppError::Validation(format!(
                    "Register {} ({}) is read-only",
                    address, reg.identifier
                )));
            }
        }

        let encoded = encode_value(value, data_type, gain)?;
        if dry_run {
            return Ok(json!({
                "status": "dry_run",
                "address": address,
                "slave_id": slave_id,
                "data_type": data_type,
                "gain": gain,
                "value": value,
                "encoded_registers": encoded,
            }));
        }

        warn!(
            address = address,
            slave_id = slave_id,
            value = %value,
            "Executing Sigen Modbus write"
        );
        if encoded.len() == 1 {
            client.write_single_register(slave_id, address, encoded[0]).await?;
        } else {
            client.write_multiple_registers(slave_id, address, &encoded).await?;
        }
        if self.config.inter_frame_delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(self.config.inter_frame_delay_ms)).await;
        }
        // Invalidate telemetry cache after write
        *self.telemetry_cache.write().await = None;

        Ok(json!({
            "status": "written",
            "address": address,
            "slave_id": slave_id,
            "data_type": data_type,
            "gain": gain,
            "value": value,
            "encoded_registers": encoded,
        }))
    }

    pub async fn write_register(&self, req: RegisterWriteRequest) -> AppResult<Value> {
        self.ensure_enabled()?;
        self.ensure_writes_allowed()?;

        let (address, slave_id, data_type, gain): (u16, u8, String, f64) =
            if let Some(ref ident) = req.identifier {
                let reg: &RegisterDef = self
                    .catalog
                    .get_by_identifier(ident)
                    .ok_or_else(|| AppError::NotFound(format!("Unknown register identifier: {ident}")))?;
                (
                    reg.address,
                    req.slave_id.unwrap_or(reg.default_slave),
                    req.data_type.clone().unwrap_or_else(|| reg.data_type.clone()),
                    req.gain.unwrap_or(reg.gain),
                )
            } else if let Some(addr) = req.address {
                let slave = req.slave_id.unwrap_or(self.config.plant_slave_id);
                let meta = self.catalog.get_by_slave_address(slave, addr);
                (
                    addr,
                    slave,
                    req.data_type
                        .clone()
                        .or_else(|| meta.map(|m| m.data_type.clone()))
                        .unwrap_or_else(|| "U16".to_string()),
                    req.gain.or_else(|| meta.map(|m| m.gain)).unwrap_or(1.0),
                )
            } else {
                return Err(AppError::Validation(
                    "Either 'identifier' or 'address' must be provided".to_string(),
                ));
            };

        let mut client = self.client.lock().await;
        self.execute_write_locked(
            &mut client,
            address,
            slave_id,
            &data_type,
            gain,
            &req.value,
            req.dry_run,
        )
        .await
    }

    pub async fn set_ess_soc_limits(&self, req: SocControlRequest) -> AppResult<Value> {
        self.ensure_enabled()?;
        self.ensure_writes_allowed()?;

        if let Some(v) = req.backup_soc_percent {
            if !(0.0..=100.0).contains(&v) {
                return Err(AppError::Validation("backup_soc_percent must be 0..=100".to_string()));
            }
        }
        if let Some(v) = req.charge_cutoff_soc_percent {
            if !(50.0..=100.0).contains(&v) {
                return Err(AppError::Validation(
                    "charge_cutoff_soc_percent must be 50..=100".to_string(),
                ));
            }
        }
        if let Some(v) = req.discharge_cutoff_soc_percent {
            if !(5.0..=90.0).contains(&v) {
                return Err(AppError::Validation(
                    "discharge_cutoff_soc_percent must be 5..=90".to_string(),
                ));
            }
        }

        let plant = self.config.plant_slave_id;
        let mut client = self.client.lock().await;
        let mut results = Vec::new();
        if let Some(v) = req.backup_soc_percent {
            results.push(
                self.execute_write_locked(&mut client, 40046, plant, "U16", 10.0, &json!(v), req.dry_run)
                    .await?,
            );
        }
        if let Some(v) = req.charge_cutoff_soc_percent {
            results.push(
                self.execute_write_locked(&mut client, 40047, plant, "U16", 10.0, &json!(v), req.dry_run)
                    .await?,
            );
        }
        if let Some(v) = req.discharge_cutoff_soc_percent {
            results.push(
                self.execute_write_locked(&mut client, 40048, plant, "U16", 10.0, &json!(v), req.dry_run)
                    .await?,
            );
        }
        if results.is_empty() {
            return Err(AppError::Validation("No SOC fields specified".to_string()));
        }
        Ok(json!({ "status": if req.dry_run { "dry_run" } else { "ok" }, "operations": results }))
    }

    pub async fn set_ems_control(&self, req: EmsControlRequest) -> AppResult<Value> {
        self.ensure_enabled()?;
        self.ensure_writes_allowed()?;

        if let Some(mode) = req.remote_ems_control_mode {
            if mode > 6 {
                return Err(AppError::Validation(
                    "remote_ems_control_mode must be 0..=6".to_string(),
                ));
            }
        }
        for (name, val) in [
            ("ess_max_charging_limit_kw", req.ess_max_charging_limit_kw),
            ("ess_max_discharging_limit_kw", req.ess_max_discharging_limit_kw),
            ("grid_max_export_limit_kw", req.grid_max_export_limit_kw),
        ] {
            if let Some(v) = val {
                if !(0.0..=50.0).contains(&v) {
                    return Err(AppError::Validation(format!("{name} must be 0..=50 kW")));
                }
            }
        }

        let plant = self.config.plant_slave_id;
        let mut client = self.client.lock().await;
        let mut results = Vec::new();
        if let Some(enable) = req.remote_ems_enable {
            results.push(
                self.execute_write_locked(
                    &mut client,
                    40029,
                    plant,
                    "U16",
                    1.0,
                    &json!(if enable { 1 } else { 0 }),
                    req.dry_run,
                )
                .await?,
            );
        }
        if let Some(mode) = req.remote_ems_control_mode {
            results.push(
                self.execute_write_locked(&mut client, 40031, plant, "U16", 1.0, &json!(mode), req.dry_run)
                    .await?,
            );
        }
        if let Some(v) = req.ess_max_charging_limit_kw {
            results.push(
                self.execute_write_locked(&mut client, 40032, plant, "U32", 1000.0, &json!(v), req.dry_run)
                    .await?,
            );
        }
        if let Some(v) = req.ess_max_discharging_limit_kw {
            results.push(
                self.execute_write_locked(&mut client, 40034, plant, "U32", 1000.0, &json!(v), req.dry_run)
                    .await?,
            );
        }
        if let Some(v) = req.grid_max_export_limit_kw {
            results.push(
                self.execute_write_locked(&mut client, 40038, plant, "U32", 1000.0, &json!(v), req.dry_run)
                    .await?,
            );
        }
        if results.is_empty() {
            return Err(AppError::Validation("No EMS control fields specified".to_string()));
        }
        Ok(json!({ "status": if req.dry_run { "dry_run" } else { "ok" }, "operations": results }))
    }
}
