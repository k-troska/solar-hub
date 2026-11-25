use chrono::{DateTime, Duration, Utc};
use chrono_tz::Tz;
use std::f64::consts::PI;

use crate::db::models::WeatherHourInput;
use crate::forecast::astronomy::{day_of_year, parse_timestamp_to_utc, solar_position};

/// Spencer (1971) extraterrestrial radiation (W/m^2).
pub fn extraterrestrial_radiation(doy: u32) -> f64 {
    let b = 2.0 * PI * (doy as f64 - 1.0) / 365.0;
    1366.1
        * (1.000110
            + 0.034221 * b.cos()
            + 0.001280 * b.sin()
            + 0.000719 * (2.0 * b).cos()
            + 0.000077 * (2.0 * b).sin())
}

/// Haurwitz clear-sky GHI (W/m^2) + Erbs decomposition into (ghi, dni, dhi).
pub fn clearsky_haurwitz_erbs(apparent_zenith_deg: f64, doy: u32) -> (f64, f64, f64) {
    let cos_z = apparent_zenith_deg.to_radians().cos();
    if cos_z <= 0.01 {
        return (0.0, 0.0, 0.0);
    }
    let ghi = (1098.0 * cos_z * (-0.057 / cos_z).exp()).max(0.0);
    let dni_extra = extraterrestrial_radiation(doy);
    let kt = (ghi / (dni_extra * cos_z)).clamp(0.0, 1.0);
    let df = if kt <= 0.22 {
        1.0 - 0.09 * kt
    } else if kt <= 0.80 {
        0.9511 - 0.1604 * kt + 4.388 * kt.powi(2) - 16.638 * kt.powi(3) + 12.336 * kt.powi(4)
    } else {
        0.165
    };
    let dhi = (df * ghi).max(0.0);
    let dni = ((ghi - dhi) / cos_z).max(0.0);
    (ghi, dni, dhi)
}

/// Hay-Davies Plane-of-Array global irradiance (W/m^2).
pub fn hay_davies_poa(
    tilt_deg: f64,
    surface_azimuth_deg: f64,
    apparent_zenith_deg: f64,
    solar_azimuth_deg: f64,
    dni: f64,
    ghi: f64,
    dhi: f64,
    dni_extra: f64,
    albedo: f64,
) -> f64 {
    let tilt = tilt_deg.to_radians();
    let zen = apparent_zenith_deg.to_radians();
    let surf_az = surface_azimuth_deg.to_radians();
    let sol_az = solar_azimuth_deg.to_radians();

    let cos_aoi = (zen.cos() * tilt.cos() + zen.sin() * tilt.sin() * (sol_az - surf_az).cos())
        .max(0.0);
    let poa_beam = dni.max(0.0) * cos_aoi;

    let cos_z = zen.cos().max(0.0);
    let ai = if dni_extra > 1.0 {
        (dni.max(0.0) / dni_extra).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let rb = if cos_z > 0.0175 {
        (cos_aoi / cos_z).min(5.0)
    } else {
        0.0
    };
    let sky_view = (1.0 + tilt.cos()) / 2.0;
    let poa_sky_diffuse = dhi.max(0.0) * (ai * rb + (1.0 - ai) * sky_view);
    let poa_ground = ghi.max(0.0) * albedo * (1.0 - tilt.cos()) / 2.0;

    (poa_beam + poa_sky_diffuse + poa_ground).max(0.0)
}

/// Faiman cell temperature (°C) + PVWatts DC power -> kWh for 1 hour.
pub fn poa_to_kwh(
    poa_global: f64,
    temp_air_c: f64,
    wind_speed_ms: f64,
    capacity_kw: f64,
    performance_ratio: f64,
) -> f64 {
    let poa = poa_global.max(0.0);
    if poa <= 0.0 {
        return 0.0;
    }
    let wind = wind_speed_ms.max(0.0);
    // Faiman default u0=25.0, u1=6.84
    let temp_cell = temp_air_c + poa / (25.0 + 6.84 * wind);
    let gamma_pdc = -0.004;
    let pdc0 = capacity_kw * 1000.0;
    let dc_watts = (poa / 1000.0) * pdc0 * (1.0 + gamma_pdc * (temp_cell - 25.0));
    let kwh = (dc_watts.max(0.0) / 1000.0) * performance_ratio;
    (kwh.max(0.0) * 100.0).round() / 100.0
}

pub fn solar_midpoint_time(item: &WeatherHourInput, tz: Tz) -> Option<DateTime<Utc>> {
    parse_timestamp_to_utc(&item.time, tz).map(|dt| dt - Duration::minutes(30))
}

pub fn compute_pvlib_irradiance_hourly(
    items: &[WeatherHourInput],
    latitude: f64,
    longitude: f64,
    tilt: f64,
    azimuth: f64,
    capacity_kw: f64,
    tz: Tz,
    albedo: f64,
    performance_ratio: f64,
) -> Vec<f64> {
    if items.is_empty() {
        return Vec::new();
    }

    let has_ghi_dni_dhi = items.iter().any(|i| {
        i.shortwave_radiation.is_some()
            && i.direct_normal_irradiance.is_some()
            && i.diffuse_radiation.is_some()
    });
    let has_gti = items.iter().any(|i| i.global_tilted_irradiance.is_some());

    items
        .iter()
        .map(|item| {
            let temp = item.temperature_2m.unwrap_or(15.0);
            let wind = item.wind_speed_10m.unwrap_or(1.0).max(0.0);
            let Some(solar_dt) = solar_midpoint_time(item, tz) else {
                return 0.0;
            };
            let doy = day_of_year(solar_dt, tz);
            let dni_extra = extraterrestrial_radiation(doy);

            let poa = if has_ghi_dni_dhi {
                let pos = solar_position(solar_dt, latitude, longitude);
                let ghi = item.shortwave_radiation.unwrap_or(0.0).max(0.0);
                let dni = item.direct_normal_irradiance.unwrap_or(0.0).max(0.0);
                let dhi = item.diffuse_radiation.unwrap_or(0.0).max(0.0);
                hay_davies_poa(
                    tilt,
                    azimuth,
                    pos.apparent_zenith,
                    pos.azimuth,
                    dni,
                    ghi,
                    dhi,
                    dni_extra,
                    albedo,
                )
            } else if has_gti {
                item.global_tilted_irradiance.unwrap_or(0.0).max(0.0)
            } else {
                let pos = solar_position(solar_dt, latitude, longitude);
                let (ghi_c, dni_c, _) = clearsky_haurwitz_erbs(pos.apparent_zenith, doy);
                let cf = item.cloud_cover.unwrap_or(0).clamp(0, 100) as f64 / 100.0;
                let cos_z = pos.apparent_zenith.to_radians().cos().max(0.0);
                let ghi_eff = ghi_c * (1.0 - 0.80 * cf * cf);
                let dni_eff = dni_c * (1.0 - cf).powi(2);
                let dhi_eff = (ghi_eff - dni_eff * cos_z).max(0.0);
                hay_davies_poa(
                    tilt,
                    azimuth,
                    pos.apparent_zenith,
                    pos.azimuth,
                    dni_eff,
                    ghi_eff,
                    dhi_eff,
                    dni_extra,
                    albedo,
                )
            };

            poa_to_kwh(poa, temp, wind, capacity_kw, performance_ratio)
        })
        .collect()
}

pub fn compute_pvlib_custom_hourly(
    items: &[WeatherHourInput],
    latitude: f64,
    longitude: f64,
    tilt: f64,
    azimuth: f64,
    capacity_kw: f64,
    tz: Tz,
    albedo: f64,
    performance_ratio: f64,
) -> Vec<f64> {
    if items.is_empty() {
        return Vec::new();
    }

    items
        .iter()
        .map(|item| {
            let temp = item.temperature_2m.unwrap_or(15.0);
            let wind = item.wind_speed_10m.unwrap_or(1.0).max(0.0);
            let Some(solar_dt) = solar_midpoint_time(item, tz) else {
                return 0.0;
            };
            let doy = day_of_year(solar_dt, tz);
            let dni_extra = extraterrestrial_radiation(doy);
            let pos = solar_position(solar_dt, latitude, longitude);
            let (ghi_c, dni_c, _) = clearsky_haurwitz_erbs(pos.apparent_zenith, doy);
            let cos_z = pos.apparent_zenith.to_radians().cos().max(0.0);

            let has_layered = item.cloud_cover_low.is_some()
                || item.cloud_cover_mid.is_some()
                || item.cloud_cover_high.is_some();

            let (ghi_eff, dni_eff) = if has_layered {
                let c_low = item.cloud_cover_low.unwrap_or(0).clamp(0, 100) as f64 / 100.0;
                let c_mid = item.cloud_cover_mid.unwrap_or(0).clamp(0, 100) as f64 / 100.0;
                let c_high = item.cloud_cover_high.unwrap_or(0).clamp(0, 100) as f64 / 100.0;
                let dni_trans = ((1.0 - 0.85 * c_low) * (1.0 - 0.65 * c_mid) * (1.0 - 0.25 * c_high))
                    .clamp(0.0, 1.0);
                let ghi_trans = ((1.0 - 0.72 * c_low) * (1.0 - 0.45 * c_mid) * (1.0 - 0.15 * c_high))
                    .clamp(0.08, 1.0);
                (ghi_c * ghi_trans, dni_c * dni_trans)
            } else {
                let cf = item.cloud_cover.unwrap_or(0).clamp(0, 100) as f64 / 100.0;
                (ghi_c * (1.0 - 0.80 * cf * cf), dni_c * (1.0 - cf).powi(2))
            };
            let dhi_eff = (ghi_eff - dni_eff * cos_z).max(0.0);

            let poa = hay_davies_poa(
                tilt,
                azimuth,
                pos.apparent_zenith,
                pos.azimuth,
                dni_eff,
                ghi_eff,
                dhi_eff,
                dni_extra,
                albedo,
            );
            poa_to_kwh(poa, temp, wind, capacity_kw, performance_ratio)
        })
        .collect()
}

pub fn compute_simple_cloud_hourly(items: &[WeatherHourInput], capacity_kw: f64) -> Vec<f64> {
    items
        .iter()
        .map(|item| {
            let cc = item.cloud_cover.unwrap_or(100) as f64;
            let cf = (1.0 - cc / 100.0).max(0.0);
            ((cf * capacity_kw * 0.15) * 100.0).round() / 100.0
        })
        .collect()
}
