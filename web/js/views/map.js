import { api } from '../api.js';
import { avatarHtml, escapeHtml, genderBadge } from '../components/ui.js';
import { navigate } from '../router.js';

const CITY_COORDS = {
  bogor: [-6.5971, 106.806],
  jakarta: [-6.2088, 106.8456],
  'jakarta pusat': [-6.1862, 106.8341],
  'jakarta selatan': [-6.2615, 106.8106],
  'jakarta timur': [-6.225, 106.9004],
  'jakarta barat': [-6.1674, 106.7637],
  'jakarta utara': [-6.1384, 106.864],
  depok: [-6.4025, 106.7942],
  bekasi: [-6.2383, 106.9756],
  tangerang: [-6.1702, 106.6403],
  'tangerang selatan': [-6.2886, 106.7179],
  bandung: [-6.9175, 107.6191],
  cirebon: [-6.732, 108.5523],
  semarang: [-6.9667, 110.4167],
  yogyakarta: [-7.7956, 110.3695],
  solo: [-7.5755, 110.8243],
  surakarta: [-7.5755, 110.8243],
  surabaya: [-7.2575, 112.7521],
  malang: [-7.9666, 112.6326],
  medan: [3.5952, 98.6722],
  palembang: [-2.9761, 104.7754],
  makassar: [-5.1477, 119.4327],
  'banda aceh': [5.5483, 95.3238],
  padang: [-0.9471, 100.4172],
  pekanbaru: [0.5071, 101.4478],
  balikpapan: [-1.2379, 116.8529],
  banjarmasin: [-3.3186, 114.5944],
  madinah: [24.5247, 39.5692],
  makkah: [21.3891, 39.8579],
  riyadh: [24.7136, 46.6753],
  jeddah: [21.4858, 39.1925],
  kairo: [30.0444, 31.2357],
  cairo: [30.0444, 31.2357],
  'kuala lumpur': [3.139, 101.6869],
};

async function resolveCityCoords(city, country) {
  const simpleKey = (city || '').trim().toLowerCase();
  const strippedKey = simpleKey.replace(/^(kabupaten|kota|kab\.)\s+/i, '').trim();
  if (CITY_COORDS[simpleKey]) return CITY_COORDS[simpleKey];
  if (CITY_COORDS[strippedKey]) return CITY_COORDS[strippedKey];

  const cacheKey = `osm_city_coord_${simpleKey}|${(country || '').trim().toLowerCase()}`;
  try {
    const cached = localStorage.getItem(cacheKey);
    if (cached) return JSON.parse(cached);
  } catch {
    // ignore
  }

  try {
    const q = encodeURIComponent([city, country].filter(Boolean).join(', '));
    const res = await fetch(`https://nominatim.openstreetmap.org/search?q=${q}&format=json&limit=1`);
    const data = await res.json();
    if (Array.isArray(data) && data.length > 0) {
      const coords = [parseFloat(data[0].lat), parseFloat(data[0].lon)];
      try {
        localStorage.setItem(cacheKey, JSON.stringify(coords));
      } catch {
        // ignore
      }
      return coords;
    }
  } catch {
    // ignore
  }
  return null;
}

export async function renderMapView(container) {
  let selectedCity = '';
  let selectedWorkplace = '';
  let selectedEducation = '';

  async function load() {
    container.innerHTML = `<div class="card muted">Memuat sebaran alumni...</div>`;
    const params = new URLSearchParams();
    if (selectedCity) params.set('city', selectedCity);
    if (selectedWorkplace) params.set('institution', selectedWorkplace);
    if (selectedEducation) params.set('education', selectedEducation);
    const qs = params.toString() ? `?${params.toString()}` : '';
    const data = await api.get(`/directory/alumni${qs}`);
    render(data);
  }

  function render(data) {
    const totalMapped = data.distribution.reduce((acc, d) => acc + d.alumni_count, 0);
    const hasFilter = Boolean(selectedCity || selectedWorkplace || selectedEducation);
    const activeLabels = [
      selectedCity ? `Kota: ${selectedCity}` : '',
      selectedWorkplace ? `Lembaga Kerja: ${selectedWorkplace}` : '',
      selectedEducation ? `Tempat Kuliah: ${selectedEducation}` : '',
    ].filter(Boolean);

    container.innerHTML = `
      <div class="card stack">
        <div class="row-between">
          <div>
            <h2 style="margin:0; font-size:1.2rem;">Sebaran Alumni</h2>
            <p class="muted" style="margin:0.15rem 0 0;">Peta kota (${data.distribution.length} kota · ${totalMapped} alumni), lembaga kerja, &amp; tempat kuliah</p>
          </div>
          ${
            hasFilter
              ? `<button class="btn btn-secondary btn-sm" id="reset-map-city-btn">Reset Filter</button>`
              : `<span class="badge success">OpenStreetMap · Fokus Kota</span>`
          }
        </div>
        <div id="dedicated-alumni-map" style="height:360px; width:100%; border-radius:10px; border:1px solid var(--brand-border); z-index:1;"></div>
        <div class="row">
          ${
            data.distribution.length === 0
              ? `<span class="muted">Belum ada data kota domisili alumni.</span>`
              : data.distribution
                  .map(
                    (d) =>
                      `<button type="button" class="badge city-chip" data-city="${escapeHtml(d.city)}" style="border:none; cursor:pointer; ${selectedCity === d.city ? 'background:var(--brand-primary); color:#fff;' : ''}">${escapeHtml(d.city)} (${d.alumni_count})</button>`,
                  )
                  .join('')
          }
        </div>
      </div>

      <div style="display:grid; grid-template-columns:repeat(auto-fit, minmax(260px, 1fr)); gap:1rem;">
        <div class="card stack">
          <h3 class="card-title" style="margin:0;">Sebaran Lembaga Kerja / Pengabdian</h3>
          <div class="row">
            ${
              (data.workplace_distribution || []).length === 0
                ? `<span class="muted">Belum ada data lembaga kerja/pengabdian.</span>`
                : data.workplace_distribution
                    .map(
                      (w) =>
                        `<button type="button" class="badge workplace-chip" data-name="${escapeHtml(w.name)}" style="border:none; cursor:pointer; ${selectedWorkplace === w.name ? 'background:var(--brand-primary); color:#fff;' : ''}">${escapeHtml(w.name)} (${w.alumni_count})</button>`,
                    )
                    .join('')
            }
          </div>
        </div>

        <div class="card stack">
          <h3 class="card-title" style="margin:0;">Sebaran Tempat Kuliah / Studi Lanjut</h3>
          <div class="row">
            ${
              (data.education_distribution || []).length === 0
                ? `<span class="muted">Belum ada data tempat kuliah alumni.</span>`
                : data.education_distribution
                    .map(
                      (ed) =>
                        `<button type="button" class="badge edu-chip" data-name="${escapeHtml(ed.name)}" style="border:none; cursor:pointer; ${selectedEducation === ed.name ? 'background:var(--brand-primary); color:#fff;' : ''}">${escapeHtml(ed.name)} (${ed.alumni_count})</button>`,
                    )
                    .join('')
            }
          </div>
        </div>
      </div>

      <div class="card stack">
        <h3 class="card-title" style="margin:0;">
          ${hasFilter ? `Alumni (${escapeHtml(activeLabels.join(' · '))}) — ${data.items.length}` : `Daftar Alumni Terdata (${data.items.length})`}
        </h3>
        ${
          data.items.length === 0
            ? `<span class="muted">Tidak ada alumni pada filter terpilih.</span>`
            : data.items
                .map(
                  (u) => `
          <div class="list-item row-between">
            <div class="row">
              ${avatarHtml(u.full_name, u.gender, u.avatar_url)}
              <div>
                <div class="row">
                  <strong>${escapeHtml(u.full_name)}</strong>
                  ${genderBadge(u.gender)}
                  <span class="badge">Angkatan ${u.graduation_year}</span>
                </div>
                <div class="muted">${escapeHtml([u.current_institution, u.city, u.country].filter(Boolean).join(' · '))}</div>
              </div>
            </div>
            <button class="btn btn-secondary btn-sm view-map-prof-btn" data-id="${escapeHtml(u.id)}">Profil</button>
          </div>`,
                )
                .join('')
        }
      </div>
    `;

    document.getElementById('reset-map-city-btn')?.addEventListener('click', () => {
      selectedCity = '';
      selectedWorkplace = '';
      selectedEducation = '';
      load();
    });

    container.querySelectorAll('.city-chip').forEach((chip) => {
      chip.addEventListener('click', () => {
        selectedCity = selectedCity === chip.dataset.city ? '' : chip.dataset.city || '';
        load();
      });
    });

    container.querySelectorAll('.workplace-chip').forEach((chip) => {
      chip.addEventListener('click', () => {
        selectedWorkplace = selectedWorkplace === chip.dataset.name ? '' : chip.dataset.name || '';
        load();
      });
    });

    container.querySelectorAll('.edu-chip').forEach((chip) => {
      chip.addEventListener('click', () => {
        selectedEducation = selectedEducation === chip.dataset.name ? '' : chip.dataset.name || '';
        load();
      });
    });

    container.querySelectorAll('.view-map-prof-btn').forEach((btn) => {
      btn.addEventListener('click', () => navigate(`/alumni/${btn.dataset.id}`));
    });

    initMap(data.distribution);
  }

  async function initMap(distribution) {
    const mapEl = document.getElementById('dedicated-alumni-map');
    if (!mapEl || typeof window.L === 'undefined') {
      if (mapEl) {
        mapEl.innerHTML = `<div class="muted" style="padding:1rem;">Peta OpenStreetMap tidak dapat dimuat (periksa koneksi internet).</div>`;
      }
      return;
    }

    const map = window.L.map(mapEl, { scrollWheelZoom: false }).setView([-2.5, 112.0], 5);
    window.L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
      attribution: '&copy; OpenStreetMap contributors',
      maxZoom: 18,
    }).addTo(map);

    const bounds = [];
    for (const item of distribution) {
      const coords = await resolveCityCoords(item.city, item.country);
      if (!coords) continue;
      bounds.push(coords);
      const radius = Math.min(28, 9 + item.alumni_count * 3);
      const marker = window.L.circleMarker(coords, {
        radius,
        color: '#0f4c81',
        weight: 2,
        fillColor: selectedCity === item.city ? '#e9b120' : '#1873ba',
        fillOpacity: 0.82,
      }).addTo(map);

      marker.bindPopup(`
        <div style="font-family:inherit; min-width:140px;">
          <strong>${escapeHtml(item.city)}</strong><br/>
          <span>${escapeHtml(item.country)}</span><br/>
          <strong>${item.alumni_count} Alumni</strong><br/>
          <button type="button" class="map-filter-btn" data-city="${escapeHtml(item.city)}" style="margin-top:6px; padding:4px 8px; border:none; border-radius:4px; background:#1873ba; color:#fff; cursor:pointer; font-size:12px;">
            Lihat Alumni
          </button>
        </div>
      `);
    }

    map.on('popupopen', (e) => {
      const btn = e.popup.getElement()?.querySelector('.map-filter-btn');
      btn?.addEventListener('click', () => {
        selectedCity = btn.dataset.city || '';
        load();
      });
    });

    if (bounds.length === 1) {
      map.setView(bounds[0], 10);
    } else if (bounds.length > 1) {
      map.fitBounds(bounds, { padding: [32, 32], maxZoom: 11 });
    }
  }

  load();
}
