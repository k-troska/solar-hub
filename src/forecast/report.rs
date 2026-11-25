use crate::db::models::ReportData;

pub fn format_cli_report(report: &ReportData) -> String {
    let mut lines = Vec::new();
    lines.push("============================================================".to_string());
    lines.push("SOLAR PRODUCTION FORECAST VS. ACTUAL REPORT".to_string());
    lines.push("============================================================".to_string());
    lines.push(format!(
        "Days tracked: {} | With actuals: {} | Total actual: {:.2} kWh",
        report.summary.total_days, report.summary.days_with_actual, report.summary.total_actual_kwh
    ));
    lines.push("------------------------------------------------------------".to_string());
    lines.push(format!(
        "{:<24} {:>6} {:>10} {:>8} {:>9}",
        "Algorithm", "Days", "Pred(kWh)", "MAE", "Accuracy"
    ));
    for (name, stats) in &report.summary.algorithms {
        let mae = stats
            .mae_kwh
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "—".to_string());
        let acc = stats
            .mean_accuracy_pct
            .map(|v| format!("{v:.1}%"))
            .unwrap_or_else(|| "—".to_string());
        lines.push(format!(
            "{:<24} {:>6} {:>10.2} {:>8} {:>9}",
            name, stats.days_count, stats.total_predicted_kwh, mae, acc
        ));
    }
    lines.push("------------------------------------------------------------".to_string());
    for day in report.days.iter().take(14) {
        let pvlib = day
            .predictions
            .get("pvlib_irradiance")
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "—".to_string());
        let actual = day
            .actual_energy_kwh
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "—".to_string());
        lines.push(format!("{} | pvlib={} kWh | actual={} kWh", day.date, pvlib, actual));
    }
    lines.join("\n")
}

pub fn generate_html_report(report: &ReportData) -> String {
    let mut algo_rows = String::new();
    for (name, stats) in &report.summary.algorithms {
        let mae = stats
            .mae_kwh
            .map(|v| format!("{v:.2} kWh"))
            .unwrap_or_else(|| "—".to_string());
        let acc = stats
            .mean_accuracy_pct
            .map(|v| format!("{v:.1}%"))
            .unwrap_or_else(|| "—".to_string());
        algo_rows.push_str(&format!(
            "<tr><td><strong>{}</strong></td><td>{}</td><td>{:.2} kWh</td><td>{}</td><td>{}</td></tr>",
            name, stats.days_count, stats.total_predicted_kwh, mae, acc
        ));
    }

    let mut day_rows = String::new();
    for day in &report.days {
        let pred = day
            .predictions
            .get("pvlib_irradiance")
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "—".to_string());
        let custom = day
            .predictions
            .get("pvlib_irradiance_custom")
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "—".to_string());
        let fs = day
            .predictions
            .get("forecast_solar")
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "—".to_string());
        let actual = day
            .actual_energy_kwh
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "—".to_string());
        day_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            day.date,
            day.avg_cloud_cover
                .map(|c| format!("{c:.0}%"))
                .unwrap_or_else(|| "—".to_string()),
            pred,
            custom,
            fs,
            actual
        ));
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>Solar Hub Forecast Report</title>
<style>
body {{ font-family: system-ui, sans-serif; margin: 24px; background: #f8fafc; color: #0f172a; }}
table {{ border-collapse: collapse; width: 100%; background: #fff; margin-bottom: 24px; }}
th, td {{ border: 1px solid #e2e8f0; padding: 8px 10px; text-align: left; }}
th {{ background: #f1f5f9; }}
</style>
</head>
<body>
<h1>Solar Hub — Production Forecast Report</h1>
<p>Days tracked: {} | Days with actuals: {} | Total actual: {:.2} kWh</p>
<h2>Algorithms</h2>
<table><thead><tr><th>Algorithm</th><th>Days</th><th>Total Predicted</th><th>MAE</th><th>Accuracy</th></tr></thead>
<tbody>{}</tbody></table>
<h2>Daily History</h2>
<table><thead><tr><th>Date</th><th>Avg Cloud</th><th>pvlib_irradiance</th><th>pvlib_custom</th><th>forecast_solar</th><th>Actual (kWh)</th></tr></thead>
<tbody>{}</tbody></table>
</body></html>"#,
        report.summary.total_days,
        report.summary.days_with_actual,
        report.summary.total_actual_kwh,
        algo_rows,
        day_rows
    )
}
