const todayIso = new Date().toISOString().slice(0, 10);
document.getElementById('forecast-date').value = todayIso;
document.getElementById('real-date').value = todayIso;

function showBanner(msg, isError = false) {
  const el = document.getElementById('banner');
  el.textContent = msg;
  el.className = 'banner ' + (isError ? 'banner-err' : 'banner-ok');
}

document.querySelectorAll('.tab').forEach((btn) => {
  btn.addEventListener('click', () => {
    document.querySelectorAll('.tab').forEach((b) => b.classList.remove('active'));
    document.querySelectorAll('.tab-panel').forEach((p) => p.classList.remove('active'));
    btn.classList.add('active');
    document.getElementById('tab-' + btn.dataset.tab).classList.add('active');
    if (btn.dataset.tab === 'registers' && !window._catalogLoaded) {
      loadCatalog();
    }
  });
});

function fmt(val, unit = '', dec = 2) {
  if (val === null || val === undefined) return '—';
  return `${Number(val).toFixed(dec)}${unit ? ' ' + unit : ''}`;
}

async function loadHealth() {
  try {
    const res = await fetch('/api/health');
    const data = await res.json();
    document.getElementById('system-meta').textContent =
      `v${data.version} · DB: ${data.database_backend} (${data.database_connected ? 'ok' : 'err'})`;
    const sp = document.getElementById('sigen-status-pill');
    const status = data.sigen?.status || 'unknown';
    sp.textContent = `Sigen: ${status}`;
    sp.className = 'pill ' + (status === 'online' ? 'ok' : 'err');

    const wp = document.getElementById('write-mode-pill');
    wp.textContent = data.sigen?.allow_writes ? 'Writes Enabled' : 'Read-Only';
    wp.className = 'pill ' + (data.sigen?.allow_writes ? 'err' : 'ok');
  } catch (e) {
    console.error(e);
  }
}

async function loadLiveTelemetry() {
  try {
    const [telRes, almRes] = await Promise.all([
      fetch('/api/sigen/telemetry'),
      fetch('/api/sigen/alarms'),
    ]);
    if (!telRes.ok) return;
    const t = await telRes.json();

    document.getElementById('pv-power').textContent = fmt(t.powers?.photovoltaic_power_kw, 'kW');
    document.getElementById('pv-daily').textContent = `Today: ${fmt(t.energy_daily?.pv_daily_generation_kwh, 'kWh')}`;
    const bp = t.powers?.battery_power_kw;
    const battState = bp > 0.02 ? 'Charging' : bp < -0.02 ? 'Discharging' : 'Idle';
    document.getElementById('batt-power').textContent = fmt(bp, 'kW');
    document.getElementById('batt-soc').textContent = `SOC: ${fmt(t.battery?.soc_percent, '%', 1)} (${battState})`;
    document.getElementById('grid-power').textContent = fmt(t.powers?.grid_power_kw, 'kW');
    document.getElementById('grid-status').textContent = `${t.grid_status} · ${t.ems_work_mode}`;
    document.getElementById('house-load').textContent = fmt(t.powers?.house_load_kw, 'kW');
    document.getElementById('load-daily').textContent = `Today: ${fmt(t.energy_cumulative?.total_load_daily_kwh, 'kWh')}`;

    const battList = document.getElementById('battery-details');
    battList.innerHTML = [
      ['Plant State', t.plant_state],
      ['EMS Mode', t.ems_work_mode],
      ['SOH', fmt(t.battery?.soh_percent, '%', 1)],
      ['Rated Capacity', fmt(t.battery?.rated_capacity_kwh, 'kWh')],
      ['Avail. Charge', fmt(t.battery?.available_charge_kwh, 'kWh')],
      ['Avail. Discharge', fmt(t.battery?.available_discharge_kwh, 'kWh')],
      ['Battery Temp', fmt(t.temperatures?.battery_avg_temp_c, '°C', 1)],
      ['PCS Temp', fmt(t.temperatures?.pcs_internal_temp_c, '°C', 1)],
    ].map(([k, v]) => `<div class="kv-key">${k}</div><div class="kv-val">${v}</div>`).join('');

    const gridList = document.getElementById('grid-pv-details');
    gridList.innerHTML = [
      ['Grid Frequency', fmt(t.ac_grid?.frequency_hz, 'Hz')],
      ['Phase A', `${fmt(t.ac_grid?.phase_a_v, 'V', 1)} / ${fmt(t.ac_grid?.phase_a_a, 'A', 2)}`],
      ['Phase B', `${fmt(t.ac_grid?.phase_b_v, 'V', 1)} / ${fmt(t.ac_grid?.phase_b_a, 'A', 2)}`],
      ['Phase C', `${fmt(t.ac_grid?.phase_c_v, 'V', 1)} / ${fmt(t.ac_grid?.phase_c_a, 'A', 2)}`],
      ['PV String 1', `${fmt(t.pv_strings?.pv1_v, 'V', 1)} / ${fmt(t.pv_strings?.pv1_a, 'A', 2)}`],
      ['PV String 2', `${fmt(t.pv_strings?.pv2_v, 'V', 1)} / ${fmt(t.pv_strings?.pv2_a, 'A', 2)}`],
      ['Grid Imported', fmt(t.energy_cumulative?.total_grid_imported_kwh, 'kWh')],
      ['Grid Exported', fmt(t.energy_cumulative?.total_grid_exported_kwh, 'kWh')],
    ].map(([k, v]) => `<div class="kv-key">${k}</div><div class="kv-val">${v}</div>`).join('');

    if (almRes.ok) {
      const a = await almRes.json();
      const ab = document.getElementById('alarm-banner');
      if (a.has_alarms) {
        const all = [...(a.pcs_alarms_1 || []), ...(a.pcs_alarms_2 || []), ...(a.ess_alarms || []), ...(a.gateway_alarms || [])];
        ab.textContent = 'Active Alarms: ' + all.map((x) => `[${x.code}] ${x.description}`).join('; ');
        ab.classList.remove('hidden');
      } else {
        ab.classList.add('hidden');
      }
    }
  } catch (e) {
    console.error(e);
  }
}

async function loadNowcast() {
  try {
    const res = await fetch('/api/nowcast');
    if (!res.ok) return;
    const d = await res.json();
    const valEl = document.getElementById('nowcast-value');
    const subEl = document.getElementById('nowcast-sub');
    const obsEl = document.getElementById('nowcast-bar-observed');
    const remEl = document.getElementById('nowcast-bar-remaining');
    const badge = document.getElementById('nowcast-badge');

    if (d.nowcast_kwh == null) {
      valEl.textContent = '— kWh';
      subEl.textContent = d.reason || 'No estimate available';
      obsEl.style.width = '0%';
      remEl.style.width = '0%';
      badge.textContent = 'n/a';
      badge.className = 'pill';
      return;
    }

    const total = d.nowcast_kwh;
    const observed = d.observed_kwh ?? 0;
    const remaining = Math.max(total - observed, 0);
    valEl.textContent = `${total.toFixed(2)} kWh`;

    const hhmm = (d.as_of || '').slice(11, 16);
    const anchor = d.daily_forecast_kwh ? d.daily_forecast_kwh[d.algorithm] : null;
    subEl.textContent =
      `as of ${hhmm} · observed ${observed.toFixed(2)} kWh` +
      (anchor != null ? ` · anchor ${d.algorithm}: ${anchor.toFixed(2)} kWh/day` : '') +
      (remaining > 0.005
        ? ` · +${remaining.toFixed(2)} kWh forecast remainder`
        : ' · day complete');

    if (total > 0.005) {
      const obsPct = Math.min((observed / total) * 100, 100);
      obsEl.style.width = `${obsPct.toFixed(1)}%`;
      remEl.style.width = `${Math.max(100 - obsPct, 0).toFixed(1)}%`;
    } else {
      obsEl.style.width = '0%';
      remEl.style.width = '0%';
    }

    const done = observed >= total - 0.005;
    badge.textContent = done ? 'final' : 'live';
    badge.className = 'pill' + (done ? ' ok' : '');
  } catch (e) {
    console.error(e);
  }
}

async function loadReport() {
  try {
    const res = await fetch('/api/report');
    const data = await res.json();
    const s = data.summary;
    const algos = s.algorithms || {};
    const pvlib = algos.pvlib_irradiance || {};

    document.getElementById('forecast-kpis').innerHTML = [
      ['Days Tracked', s.total_days],
      ['With Actuals', s.days_with_actual],
      ['Total Actual', fmt(s.total_actual_kwh, 'kWh')],
      ['pvlib MAE', fmt(pvlib.mae_kwh, 'kWh')],
      ['pvlib Accuracy', fmt(pvlib.mean_accuracy_pct, '%', 1)],
    ].map(([k, v]) => `<div class="card"><div class="metric-label">${k}</div><div class="metric-value">${v}</div></div>`).join('');

    const algoBody = document.querySelector('#algo-table tbody');
    algoBody.innerHTML = Object.entries(algos).map(([name, st]) => `
      <tr>
        <td><strong>${name}</strong></td>
        <td>${st.days_count}</td>
        <td>${fmt(st.total_predicted_kwh, 'kWh')}</td>
        <td>${st.paired_days_count > 0 ? `${fmt(st.paired_predicted_kwh)} / ${fmt(st.paired_actual_kwh)}` : '—'}</td>
        <td>${fmt(st.mae_kwh, 'kWh')}</td>
        <td>${fmt(st.mean_accuracy_pct, '%', 1)}</td>
      </tr>
    `).join('');

    const daysBody = document.querySelector('#days-table tbody');
    daysBody.innerHTML = (data.days || []).map((d) => {
      const acc = d.comparisons?.pvlib_irradiance?.accuracy_pct;
      return `
        <tr>
          <td><strong>${d.date}</strong></td>
          <td>${d.avg_cloud_cover != null ? `${d.avg_cloud_cover.toFixed(0)}%` : '—'}</td>
          <td>${fmt(d.predictions?.pvlib_irradiance)}</td>
          <td>${fmt(d.predictions?.pvlib_irradiance_custom)}</td>
          <td>${fmt(d.predictions?.forecast_solar)}</td>
          <td><strong>${fmt(d.actual_energy_kwh)}</strong></td>
          <td>${acc != null ? `${acc.toFixed(1)}%` : '—'}</td>
          <td><button class="btn btn-small" onclick="prefillReal('${d.date}', '${d.actual_energy_kwh ?? ''}')">Set</button></td>
        </tr>
      `;
    }).join('');
  } catch (e) {
    console.error(e);
  }
}

window.prefillReal = function (date, actual) {
  document.getElementById('real-date').value = date;
  document.getElementById('real-kwh').value = actual;
  document.getElementById('real-kwh').focus();
};

document.getElementById('forecast-form').addEventListener('submit', async (e) => {
  e.preventDefault();
  const res = await fetch('/api/forecast', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      date: document.getElementById('forecast-date').value,
      calculator: document.getElementById('forecast-calc').value,
    }),
  });
  const data = await res.json();
  if (!res.ok) return showBanner(data.error || 'Forecast failed', true);
  showBanner(`Updated forecast for ${data.date} (${data.source})`);
  loadReport();
});

document.getElementById('real-form').addEventListener('submit', async (e) => {
  e.preventDefault();
  const res = await fetch('/api/real_data', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      date: document.getElementById('real-date').value,
      actual_energy_kwh: Number(document.getElementById('real-kwh').value),
      notes: document.getElementById('real-notes').value || null,
    }),
  });
  const data = await res.json();
  if (!res.ok) return showBanner(data.error || 'Save failed', true);
  showBanner(`Saved actual production for ${data.date}: ${data.actual_energy_kwh} kWh`);
  loadReport();
});

async function loadCatalog() {
  window._catalogLoaded = true;
  const q = document.getElementById('reg-search').value;
  const cat = document.getElementById('reg-category').value;
  const perm = document.getElementById('reg-perm').value;
  const params = new URLSearchParams();
  if (q) params.set('q', q);
  if (cat) params.set('category', cat);
  if (perm) params.set('perm', perm);
  const res = await fetch('/api/sigen/registers/catalog?' + params.toString());
  const data = await res.json();
  const tbody = document.querySelector('#reg-table tbody');
  tbody.innerHTML = (data.registers || []).map((r) => `
    <tr>
      <td>${r.address}</td>
      <td>${r.default_slave}</td>
      <td><code>${r.identifier}</code></td>
      <td>${r.name}</td>
      <td>${r.perm}</td>
      <td>${r.data_type}</td>
      <td>${r.gain}</td>
      <td>${r.unit || '—'}</td>
      <td><button class="btn btn-small" onclick="readReg('${r.identifier}', this)">Read</button></td>
    </tr>
  `).join('');
}

window.readReg = async function (identifier, btn) {
  btn.textContent = '...';
  const res = await fetch('/api/sigen/registers/read?identifier=' + encodeURIComponent(identifier));
  const data = await res.json();
  if (!res.ok) {
    btn.textContent = 'Err';
    return;
  }
  btn.replaceWith(document.createTextNode(`${data.value} ${data.unit || ''}`.trim()));
};

['reg-search', 'reg-category', 'reg-perm'].forEach((id) => {
  document.getElementById(id).addEventListener('input', loadCatalog);
});

loadHealth();
loadLiveTelemetry();
loadNowcast();
loadReport();
setInterval(loadLiveTelemetry, 5000);
setInterval(loadHealth, 15000);
setInterval(loadNowcast, 60000);
