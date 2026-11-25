use serde::{Deserialize, Serialize};

pub const SLAVE_PLANT_BROADCAST: u8 = 0;
pub const SLAVE_DEFAULT_INVERTER: u8 = 1;
pub const SLAVE_PLANT: u8 = 247;

/// Start/stop and critical hardware-control registers blocked unless `allow_dangerous_writes = true`.
pub const DANGEROUS_REGISTERS: &[u16] = &[40000, 40500, 41000, 42000];

pub fn ems_work_mode_name(code: i64) -> String {
    match code {
        0 => "MAX_SELF_CONSUMPTION".to_string(),
        1 => "AI_MODE".to_string(),
        2 => "TOU".to_string(),
        5 => "FULL_FEED_IN_TO_GRID".to_string(),
        7 => "REMOTE_EMS_MODE".to_string(),
        9 => "CUSTOM".to_string(),
        other => other.to_string(),
    }
}

pub fn grid_status_name(code: i64) -> String {
    match code {
        0 => "ON_GRID".to_string(),
        1 => "OFF_GRID_AUTO".to_string(),
        2 => "OFF_GRID_MANUAL".to_string(),
        other => other.to_string(),
    }
}

pub fn running_state_name(code: i64) -> String {
    match code {
        0x00 => "STANDBY".to_string(),
        0x01 => "RUNNING".to_string(),
        0x02 => "FAULT".to_string(),
        0x03 => "SHUTDOWN".to_string(),
        0x07 => "ENVIRONMENTAL_ABNORMALITY".to_string(),
        other => other.to_string(),
    }
}

pub fn remote_ems_control_mode_name(code: i64) -> String {
    match code {
        0x00 => "PCS_REMOTE_CONTROL".to_string(),
        0x01 => "STANDBY".to_string(),
        0x02 => "MAXIMUM_SELF_CONSUMPTION".to_string(),
        0x03 => "COMMAND_CHARGING_GRID_FIRST".to_string(),
        0x04 => "COMMAND_CHARGING_PV_FIRST".to_string(),
        0x05 => "COMMAND_DISCHARGING_PV_FIRST".to_string(),
        0x06 => "COMMAND_DISCHARGING_ESS_FIRST".to_string(),
        other => other.to_string(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmFlag {
    pub code: u16,
    pub description: String,
    pub severity: String,
    pub bit: u8,
}

const PCS_ALARM_1: &[(u8, u16, &str, &str)] = &[
    (0, 1001, "Software version mismatch", "Critical"),
    (1, 1002, "Low insulation resistance", "Critical"),
    (2, 1003, "Over-temperature", "Critical"),
    (3, 1004, "Equipment fault", "Critical"),
    (4, 1005, "System grounding fault", "General"),
    (5, 1006, "PV string over-voltage", "Critical"),
    (6, 1007, "PV string reversely connected", "Critical"),
    (7, 1008, "PV string back-filling", "Critical"),
    (8, 1009, "AFCI fault", "Critical"),
    (9, 1010, "Grid power outage", "Critical"),
    (10, 1011, "Grid over-voltage", "Critical"),
    (11, 1012, "Grid under-voltage", "Critical"),
    (12, 1013, "Grid over-frequency", "Critical"),
    (13, 1014, "Grid under-frequency", "Critical"),
    (14, 1015, "Grid voltage imbalance", "Critical"),
    (15, 1016, "DC component of output current out of limit", "Critical"),
];

const PCS_ALARM_2: &[(u8, u16, &str, &str)] = &[
    (0, 1017, "Leak current out of limit", "Critical"),
    (1, 1018, "Communication abnormal", "General"),
    (2, 1019, "System internal protection", "Critical"),
    (3, 1020, "AFCI self-checking circuit fault", "Critical"),
    (4, 1021, "Off-grid protection", "Critical"),
    (5, 1022, "Manual operation protection", "Critical"),
    (7, 1024, "Abnormal phase sequence", "Critical"),
    (8, 1025, "Short circuit to PE", "Critical"),
    (9, 1026, "Soft start failure", "Critical"),
];

const ESS_ALARM: &[(u8, u16, &str, &str)] = &[
    (0, 2001, "Software version mismatch", "Critical"),
    (1, 2002, "Energy storage module low insulation resistance to ground", "General"),
    (2, 2003, "The temperature is too high", "Critical"),
    (3, 2004, "Equipment fault", "Critical"),
    (4, 2005, "Under-temperature", "Critical"),
    (5, 2008, "Internal protection", "Critical"),
    (6, 2009, "Thermal runaway", "Critical"),
];

const GATEWAY_ALARM: &[(u8, u16, &str, &str)] = &[
    (0, 3001, "Software version mismatch", "Critical"),
    (1, 3002, "The temperature is too high", "Critical"),
    (2, 3003, "Equipment fault", "Critical"),
    (3, 3004, "Excessive leakage current in off-grid output", "Critical"),
    (4, 3005, "N line grounding fault", "Critical"),
    (5, 3006, "Abnormal phase sequence of grid wiring", "Critical"),
    (6, 3007, "Abnormal phase sequence of inverter wiring", "Critical"),
    (7, 3008, "Grid phase loss", "Critical"),
];

fn parse_map(val: u16, map: &[(u8, u16, &str, &str)]) -> Vec<AlarmFlag> {
    if val == 0 {
        return Vec::new();
    }
    map.iter()
        .filter(|(bit, _, _, _)| (val & (1 << bit)) != 0)
        .map(|(bit, code, desc, sev)| AlarmFlag {
            code: *code,
            description: (*desc).to_string(),
            severity: (*sev).to_string(),
            bit: *bit,
        })
        .collect()
}

pub fn parse_pcs_alarms_1(val: u16) -> Vec<AlarmFlag> {
    parse_map(val, PCS_ALARM_1)
}
pub fn parse_pcs_alarms_2(val: u16) -> Vec<AlarmFlag> {
    parse_map(val, PCS_ALARM_2)
}
pub fn parse_ess_alarms(val: u16) -> Vec<AlarmFlag> {
    parse_map(val, ESS_ALARM)
}
pub fn parse_gateway_alarms(val: u16) -> Vec<AlarmFlag> {
    parse_map(val, GATEWAY_ALARM)
}
