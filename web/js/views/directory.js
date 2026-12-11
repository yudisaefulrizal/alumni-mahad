import { api } from '../api.js';
import { escapeHtml, genderBadge, initials, openModal, toast } from '../components/ui.js';
import { attachCityDatalist, mountRegionPicker } from '../components/region-picker.js';
import { navigate } from '../router.js';

const CITY_COORDS = {
  bogor: [-6.5971, 106.806],
  'kabupaten bogor': [-6.5518, 106.6291],
  jakarta: [-6.2088, 106.8456],
  depok: [-6.4025, 106.7942],
  bekasi: [-6.2383, 106.9756],
  tangerang: [-6.1702, 106.6403],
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
  bandaaceh: [5.5483, 95.3238],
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
  const key = `${(city || '').trim().toLowerCase()}|${(country || '').trim().toLowerCase()}`;
  const simpleKey = (city || '').trim().toLowerCase();
  const strippedKey = simpleKey.replace(/^(kabupaten|kota|kab\.)\s+/i, '').trim();
  if (CITY_COORDS[simpleKey]) return CITY_COORDS[simpleKey];
  if (CITY_COORDS[strippedKey]) return CITY_COORDS[strippedKey];

  const cacheKey = `osm_city_coord_${key}`;
  try {
    const cached = localStorage.getItem(cacheKey);
    if (cached) return JSON.parse(cached);
  } catch {
    // ignore storage error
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
        // ignore storage error
      }
      return coords;
    }
  } catch {
    // fallback silently
  }
  return null;
}

export async function renderDirectoryView(container) {
  let activeTab = 'alumni';
  let filters = { q: '', graduation_year: '', city: '', skill: '', institution: '' };

  async function load() {
    container.innerHTML = `<div class="card muted">Memuat direktori...</div>`;
    if (activeTab === 'alumni') {
      const params = new URLSearchParams();
      Object.entries(filters).forEach(([k, v]) => {
        if (String(v).trim()) params.set(k, String(v).trim());
      });
      const data = await api.get(`/directory/alumni?${params.toString()}`);
      renderAlumniTab(data);
    } else {
      const institutions = await api.get('/institutions');
      renderInstitutionsTab(institutions);
    }
  }

  function renderAlumniTab(data) {
    container.innerHTML = `
      <div class="card">
        <div class="tabs">
          <button class="tab-btn active" id="dir-tab-alumni">Direktori &amp; Sebaran Alumni</button>
          <button class="tab-btn" id="dir-tab-inst">Lembaga Pendidikan &amp; Dakwah</button>
        </div>
        <form id="search-alumni-form" class="form-grid" style="grid-template-columns:repeat(auto-fit, minmax(150px, 1fr));">
          <div class="field"><label>Nama / Peran</label><input name="q" value="${escapeHtml(filters.q)}" placeholder="Cari nama..." /></div>
          <div class="field"><label>Angkatan</label><input name="graduation_year" type="number" value="${escapeHtml(filters.graduation_year)}" placeholder="2018" /></div>
          <div class="field"><label>Kota</label><input name="city" value="${escapeHtml(filters.city)}" placeholder="Bogor" /></div>
          <div class="field"><label>Keahlian</label><input name="skill" value="${escapeHtml(filters.skill)}" placeholder="Tahfizh, Arab..." /></div>
          <div class="field"><label>Lembaga</label><input name="institution" value="${escapeHtml(filters.institution)}" placeholder="Ma'had..." /></div>
          <div class="field" style="display:flex; align-items:end;"><button class="btn" type="submit" style="width:100%;">Saring</button></div>
        </form>
      </div>

      <div class="card stack">
        <div class="row-between">
          <h3 class="card-title" style="margin:0;">Peta &amp; Ringkasan Sebaran Kota (${data.distribution.length} kota aktif)</h3>
          <span class="muted">Fokus tingkat kota · OpenStreetMap</span>
        </div>
        <div id="alumni-map" style="height:290px; width:100%; border-radius:10px; border:1px solid var(--brand-border); z-index:1;"></div>
        <div class="row">
          ${
            data.distribution.length === 0
              ? `<span class="muted">Belum ada data kota domisili.</span>`
              : data.distribution
                  .map(
                    (d) =>
                      `<button type="button" class="badge city-filter-chip" data-city="${escapeHtml(d.city)}" style="border:none; cursor:pointer;">${escapeHtml(d.city)}, ${escapeHtml(d.country)} (${d.alumni_count})</button>`,
                  )
                  .join('')
          }
        </div>
      </div>

      <div class="stack">
        ${
          data.items.length === 0
            ? `<div class="card muted">Tidak ada alumni yang sesuai kriteria pencarian.</div>`
            : data.items
                .map(
                  (u) => `
          <div class="card row-between">
            <div class="row">
              <div class="avatar ${u.gender === 'akhwat' ? 'akhwat' : ''}">${initials(u.full_name)}</div>
              <div>
                <div class="row">
                  <strong>${escapeHtml(u.full_name)}</strong>
                  ${genderBadge(u.gender)}
                  <span class="badge">Angkatan ${u.graduation_year}</span>
                </div>
                <div class="muted">${escapeHtml(u.headline || u.current_role || 'Alumni Ma\'had')}</div>
                <div class="muted">${escapeHtml([u.current_institution, u.city, u.country].filter(Boolean).join(' · '))}</div>
              </div>
            </div>
            <button class="btn btn-secondary btn-sm view-profile-btn" data-id="${escapeHtml(u.id)}">Lihat Profil</button>
          </div>
        `,
                )
                .join('')
        }
      </div>
    `;

    bindCommonTabs();
    initAlumniMap(data.distribution);
    attachCityDatalist(document.querySelector('#search-alumni-form input[name="city"]'));
    container.querySelectorAll('.city-filter-chip').forEach((chip) => {
      chip.addEventListener('click', () => {
        filters.city = chip.dataset.city || '';
        load();
      });
    });
    document.getElementById('search-alumni-form')?.addEventListener('submit', (e) => {
      e.preventDefault();
      filters = Object.fromEntries(new FormData(e.target).entries());
      load();
    });
    container.querySelectorAll('.view-profile-btn').forEach((btn) => {
      btn.addEventListener('click', () => navigate(`/alumni/${btn.dataset.id}`));
    });
  }

  function renderInstitutionsTab(institutions) {
    container.innerHTML = `
      <div class="card row-between">
        <div class="tabs" style="margin:0; border:none; padding:0;">
          <button class="tab-btn" id="dir-tab-alumni">Direktori &amp; Sebaran Alumni</button>
          <button class="tab-btn active" id="dir-tab-inst">Lembaga Pendidikan &amp; Dakwah</button>
        </div>
        <button class="btn btn-sm" id="add-inst-btn">+ Daftarkan Lembaga</button>
      </div>

      <div class="stack">
        ${
          institutions.length === 0
            ? `<div class="card muted">Belum ada lembaga terdaftar.</div>`
            : institutions
                .map(
                  (inst) => `
          <div class="card stack">
            <div class="row-between">
              <div>
                <h4 style="margin:0;">${escapeHtml(inst.name)}</h4>
                <div class="muted">${escapeHtml(inst.category.replace(/_/g, ' '))} · ${escapeHtml(inst.city)}, ${escapeHtml(inst.country)}</div>
              </div>
              <span class="badge success">${inst.alumni_count} Alumni Mengabdi</span>
            </div>
            <p style="margin:0;">${escapeHtml(inst.description || '-')}</p>
            <div class="row-between">
              <span class="muted">Kontak Resmi: ${escapeHtml(inst.official_contact || '-')}</span>
              <button class="btn btn-secondary btn-sm join-inst-btn" data-id="${escapeHtml(inst.id)}">Saya Mengabdi di Sini</button>
            </div>
          </div>
        `,
                )
                .join('')
        }
      </div>
    `;

    bindCommonTabs();
    document.getElementById('add-inst-btn')?.addEventListener('click', () => {
      openModal(
        'Daftarkan Lembaga Pendidikan / Dakwah',
        `<form id="inst-form" class="form-grid">
          <div class="field"><label>Nama Lembaga</label><input name="name" required /></div>
          <div class="field"><label>Kategori</label>
            <select name="category">
              <option value="pondok_pesantren">Pondok Pesantren</option>
              <option value="mahad_tahfizh">Ma'had Tahfizh</option>
              <option value="sekolah_islam">Sekolah Islam</option>
              <option value="majelis_taklim">Majelis Taklim</option>
              <option value="lembaga_dakwah">Lembaga Dakwah</option>
              <option value="yayasan_pendidikan">Yayasan Pendidikan</option>
            </select>
          </div>
          <div id="inst-region-picker"></div>
          <div class="field"><label>Peran Anda</label>
            <select name="my_role">
              <option value="pengajar">Pengajar</option>
              <option value="dai">Dai</option>
              <option value="mudir">Mudir / Pimpinan</option>
              <option value="pengurus">Pengurus</option>
            </select>
          </div>
          <div class="field"><label>Kontak Resmi Lembaga</label><input name="official_contact" /></div>
          <div class="field"><label>Deskripsi Singkat</label><textarea name="description"></textarea></div>
          <button type="submit" class="btn">Simpan Lembaga</button>
        </form>`,
        (close) => {
          const rp = document.getElementById('inst-region-picker');
          if (rp) mountRegionPicker(rp, { provinceName: 'province', cityName: 'city', countryName: 'country', required: true });
          document.getElementById('inst-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            try {
              await api.post('/institutions', Object.fromEntries(new FormData(e.target).entries()));
              toast('Lembaga berhasil ditambahkan');
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    });

    container.querySelectorAll('.join-inst-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          await api.post(`/institutions/${btn.dataset.id}/join`, {});
          toast('Anda tertaut ke lembaga ini');
          load();
        } catch (err) {
          toast(err.message, true);
        }
      });
    });
  }

  async function initAlumniMap(distribution) {
    const mapEl = document.getElementById('alumni-map');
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
      const radius = Math.min(26, 8 + item.alumni_count * 3);
      const marker = window.L.circleMarker(coords, {
        radius,
        color: '#0f4c81',
        weight: 2,
        fillColor: '#1873ba',
        fillOpacity: 0.78,
      }).addTo(map);

      marker.bindPopup(`
        <div style="font-family:inherit; min-width:140px;">
          <strong>${escapeHtml(item.city)}</strong><br/>
          <span>${escapeHtml(item.country)}</span><br/>
          <strong>${item.alumni_count} Alumni</strong><br/>
          <button type="button" class="map-city-btn" data-city="${escapeHtml(item.city)}" style="margin-top:6px; padding:4px 8px; border:none; border-radius:4px; background:#1873ba; color:#fff; cursor:pointer; font-size:12px;">
            Saring Kota Ini
          </button>
        </div>
      `);
    }

    map.on('popupopen', (e) => {
      const btn = e.popup.getElement()?.querySelector('.map-city-btn');
      btn?.addEventListener('click', () => {
        filters.city = btn.dataset.city || '';
        load();
      });
    });

    if (bounds.length === 1) {
      map.setView(bounds[0], 10);
    } else if (bounds.length > 1) {
      map.fitBounds(bounds, { padding: [30, 30], maxZoom: 11 });
    }
  }

  function bindCommonTabs() {
    document.getElementById('dir-tab-alumni')?.addEventListener('click', () => {
      activeTab = 'alumni';
      load();
    });
    document.getElementById('dir-tab-inst')?.addEventListener('click', () => {
      activeTab = 'institutions';
      load();
    });
  }

  load();
}
