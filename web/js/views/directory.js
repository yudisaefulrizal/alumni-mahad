import { api } from '../api.js';
import { avatarHtml, escapeHtml, genderBadge, openModal, toast } from '../components/ui.js';
import { attachCityDatalist, mountRegionPicker } from '../components/region-picker.js';
import { navigate } from '../router.js';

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
          <h3 class="card-title" style="margin:0;">Ringkasan Sebaran Wilayah (${data.distribution.length} kota aktif)</h3>
          <button type="button" class="btn btn-secondary btn-sm" id="open-map-page-btn">Buka Peta Sebaran</button>
        </div>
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
              ${avatarHtml(u.full_name, u.gender, u.avatar_url)}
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
    document.getElementById('open-map-page-btn')?.addEventListener('click', () => navigate('/map'));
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
