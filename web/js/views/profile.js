import { api } from '../api.js';
import { setState, state } from '../state.js';
import { avatarHtml, escapeHtml, genderBadge, openModal, toast } from '../components/ui.js';
import { attachCityDatalist, mountRegionPicker } from '../components/region-picker.js';

export async function renderProfileView(container, alumniId) {
  const targetId = alumniId || state.user?.id;
  if (!targetId) return;

  async function load() {
    container.innerHTML = `<div class="card muted">Memuat profil alumni...</div>`;
    try {
      const detail = await api.get(`/alumni/${encodeURIComponent(targetId)}`);
      render(detail);
    } catch (err) {
      container.innerHTML = `<div class="card muted">Gagal memuat profil: ${escapeHtml(err.message)}</div>`;
    }
  }

  function render(detail) {
    const p = detail.profile;
    const isMe = state.user?.id === p.id;
    const sameGender = state.user?.gender === p.gender;

    container.innerHTML = `
      <div class="card profile-cover-card">
        <div class="profile-cover-banner lg"></div>
        <div class="profile-cover-body stack">
          <div class="row-between" style="align-items:flex-end;">
            ${avatarHtml(p.full_name, p.gender, p.avatar_url, 'lg profile-avatar-overlap')}
            <div class="row" style="margin-top:0.6rem;">
              ${
                isMe
                  ? `<button class="btn btn-sm" id="edit-profile-btn">Sunting Profil</button>`
                  : !sameGender
                    ? `<span class="badge warn">Terjaga Adab Lintas-Gender</span>`
                    : ''
              }
            </div>
          </div>
          <div>
            <div class="row">
              <h2 style="margin:0; font-size:1.3rem;">${escapeHtml(p.full_name)}</h2>
              ${genderBadge(p.gender)}
              <span class="badge">Angkatan ${p.graduation_year}</span>
            </div>
            <div class="muted" style="margin-top:0.2rem;">${escapeHtml(p.headline || p.current_role || '')}</div>
            <div class="muted">${escapeHtml([p.current_institution, p.city, p.province, p.country].filter(Boolean).join(' · '))}</div>
          </div>
          ${p.bio ? `<p style="margin:0;">${escapeHtml(p.bio)}</p>` : ''}
          <div class="privacy-box">
            ${
              p.can_view_contact
                ? `<strong>Kontak Pribadi:</strong> Email: ${escapeHtml(p.email || '-')} · WA: ${escapeHtml(p.whatsapp || '-')} · Telegram: ${escapeHtml(p.telegram || '-')}`
                : `Kontak pribadi disembunyikan sesuai pengaturan privasi &amp; adab komunitas Ma'had.`
            }
          </div>
        </div>
      </div>

      <div class="card stack">
        <div class="row-between">
          <h3 class="card-title" style="margin:0;">Riwayat Hafalan &amp; Sanad Keilmuan</h3>
          ${isMe ? `<button class="btn btn-secondary btn-sm" id="add-tahfizh-btn">+ Tambah</button>` : ''}
        </div>
        ${
          detail.tahfizh_sanad.length === 0
            ? `<span class="muted">Belum ada catatan hafalan/sanad.</span>`
            : detail.tahfizh_sanad
                .map(
                  (t) => `
            <div class="list-item row-between">
              <div>
                <strong>${escapeHtml(t.title)}</strong> <span class="badge">${escapeHtml(t.category)}</span>
                <div class="muted">${escapeHtml(t.teacher_name || '')} ${t.juz_count ? `· ${t.juz_count} Juz` : ''} ${t.year_obtained ? `· ${t.year_obtained}` : ''}</div>
              </div>
              ${
                isMe
                  ? `<div class="row">
                      <button class="btn btn-secondary btn-sm edit-tahfizh-btn" data-id="${escapeHtml(t.id)}">Edit</button>
                      <button class="btn btn-secondary btn-sm del-tahfizh-btn" data-id="${escapeHtml(t.id)}">Hapus</button>
                    </div>`
                  : ''
              }
            </div>`,
                )
                .join('')
        }
      </div>

      <div class="card stack">
        <div class="row-between">
          <h3 class="card-title" style="margin:0;">Riwayat Pengabdian &amp; Profesi</h3>
          ${isMe ? `<button class="btn btn-secondary btn-sm" id="add-exp-btn">+ Tambah</button>` : ''}
        </div>
        ${
          detail.experiences.length === 0
            ? `<span class="muted">Belum ada riwayat pengabdian/profesi.</span>`
            : detail.experiences
                .map(
                  (ex) => `
            <div class="list-item row-between">
              <div>
                <strong>${escapeHtml(ex.role_title)}</strong> — ${escapeHtml(ex.organization_name)} <span class="badge">${escapeHtml(ex.category)}</span>
                <div class="muted">${ex.start_year} - ${ex.is_current ? 'Sekarang' : ex.end_year || '-'} · ${escapeHtml(ex.city)}</div>
              </div>
              ${
                isMe
                  ? `<div class="row">
                      <button class="btn btn-secondary btn-sm edit-exp-btn" data-id="${escapeHtml(ex.id)}">Edit</button>
                      <button class="btn btn-secondary btn-sm del-exp-btn" data-id="${escapeHtml(ex.id)}">Hapus</button>
                    </div>`
                  : ''
              }
            </div>`,
                )
                .join('')
        }
      </div>

      <div class="card stack">
        <div class="row-between">
          <h3 class="card-title" style="margin:0;">Pendidikan Lanjut</h3>
          ${isMe ? `<button class="btn btn-secondary btn-sm" id="add-edu-btn">+ Tambah</button>` : ''}
        </div>
        ${
          detail.educations.length === 0
            ? `<span class="muted">Belum ada riwayat pendidikan lanjut.</span>`
            : detail.educations
                .map(
                  (ed) => `
            <div class="list-item row-between">
              <div>
                <strong>${escapeHtml(ed.degree)} ${escapeHtml(ed.field_of_study)}</strong> — ${escapeHtml(ed.institution_name)}
                <div class="muted">${ed.start_year} - ${ed.is_current ? 'Sekarang' : ed.end_year || '-'} · ${escapeHtml(ed.country)}</div>
              </div>
              ${
                isMe
                  ? `<div class="row">
                      <button class="btn btn-secondary btn-sm edit-edu-btn" data-id="${escapeHtml(ed.id)}">Edit</button>
                      <button class="btn btn-secondary btn-sm del-edu-btn" data-id="${escapeHtml(ed.id)}">Hapus</button>
                    </div>`
                  : ''
              }
            </div>`,
                )
                .join('')
        }
      </div>

      <div class="card stack">
        <div class="row-between">
          <h3 class="card-title" style="margin:0;">Keahlian &amp; Rekomendasi Sejawat</h3>
          ${isMe ? `<button class="btn btn-secondary btn-sm" id="add-skill-btn">+ Tambah</button>` : ''}
        </div>
        <div class="row">
          ${
            detail.skills.length === 0
              ? `<span class="muted">Belum ada keahlian tercatat.</span>`
              : detail.skills
                  .map(
                    (s) => `
              <div class="badge" style="gap:0.4rem; padding:0.35rem 0.65rem;">
                <span>${escapeHtml(s.skill_name)} (${escapeHtml(s.proficiency)}) · ${s.endorsements_count} rek.</span>
                ${!isMe && sameGender ? `<button class="btn btn-sm endorse-btn" data-id="${escapeHtml(s.user_skill_id)}" style="padding:0.1rem 0.4rem; font-size:0.72rem;">+Rek</button>` : ''}
                ${isMe ? `<button class="btn btn-secondary btn-sm del-skill-btn" data-id="${escapeHtml(s.user_skill_id)}" style="padding:0.05rem 0.35rem; font-size:0.75rem;" title="Hapus keahlian">×</button>` : ''}
              </div>`,
                  )
                  .join('')
          }
        </div>
      </div>
    `;

    container.querySelectorAll('.endorse-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          await api.post(`/network/skills/${btn.dataset.id}/endorse`, {});
          toast('Rekomendasi keahlian diberikan');
          load();
        } catch (err) {
          toast(err.message, true);
        }
      });
    });

    container.querySelectorAll('.del-tahfizh-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          await api.del(`/profile/tahfizh-sanad/${btn.dataset.id}`);
          toast('Riwayat dihapus');
          load();
        } catch (err) {
          toast(err.message, true);
        }
      });
    });

    container.querySelectorAll('.edit-tahfizh-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        const item = detail.tahfizh_sanad.find((x) => x.id === btn.dataset.id);
        if (item) openTahfizhModal(item);
      });
    });

    container.querySelectorAll('.del-exp-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          await api.del(`/profile/experiences/${btn.dataset.id}`);
          toast('Riwayat pengabdian dihapus');
          load();
        } catch (err) {
          toast(err.message, true);
        }
      });
    });

    container.querySelectorAll('.edit-exp-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        const item = detail.experiences.find((x) => x.id === btn.dataset.id);
        if (item) openExperienceModal(item);
      });
    });

    container.querySelectorAll('.del-edu-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          await api.del(`/profile/educations/${btn.dataset.id}`);
          toast('Riwayat pendidikan dihapus');
          load();
        } catch (err) {
          toast(err.message, true);
        }
      });
    });

    container.querySelectorAll('.edit-edu-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        const item = detail.educations.find((x) => x.id === btn.dataset.id);
        if (item) openEducationModal(item);
      });
    });

    container.querySelectorAll('.del-skill-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          await api.del(`/profile/skills/${btn.dataset.id}`);
          toast('Keahlian dihapus');
          load();
        } catch (err) {
          toast(err.message, true);
        }
      });
    });

    document.getElementById('edit-profile-btn')?.addEventListener('click', () => {
      openModal(
        'Sunting Profil Alumni',
        `<form id="edit-prof-form" class="form-grid">
          <div class="field">
            <label>Foto Profil (Otomatis skala maks 1920px &amp; konversi JPEG)</label>
            <input type="file" id="avatar-file-input" accept="image/*" />
            <input type="hidden" name="avatar_url" value="${escapeHtml(p.avatar_url || '')}" />
          </div>
          <div class="field"><label>Nama Lengkap</label><input name="full_name" value="${escapeHtml(p.full_name)}" required /></div>
          <div class="field"><label>Headline</label><input name="headline" value="${escapeHtml(p.headline)}" /></div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Peran Saat Ini</label><input name="current_role" value="${escapeHtml(p.current_role)}" /></div>
            <div class="field" style="flex:1;"><label>Lembaga</label><input name="current_institution" value="${escapeHtml(p.current_institution)}" /></div>
          </div>
          <div id="edit-region-picker"></div>
          <div class="field"><label>Negara</label><input name="country" value="${escapeHtml(p.country)}" /></div>
          <div class="row">
            <div class="field" style="flex:1;"><label>WhatsApp</label><input name="whatsapp" value="${escapeHtml(p.whatsapp || '')}" /></div>
            <div class="field" style="flex:1;"><label>Privasi Kontak</label>
              <select name="contact_visibility">
                <option value="same_gender_alumni" ${p.contact_visibility === 'same_gender_alumni' ? 'selected' : ''}>Semua Alumni Sesama Gender</option>
                <option value="admin_only" ${p.contact_visibility === 'admin_only' ? 'selected' : ''}>Admin Saja</option>
              </select>
            </div>
          </div>
          <div class="field"><label>Bio</label><textarea name="bio">${escapeHtml(p.bio)}</textarea></div>
          <button type="submit" class="btn">Simpan Perubahan</button>
        </form>`,
        (close) => {
          const rp = document.getElementById('edit-region-picker');
          if (rp) {
            mountRegionPicker(rp, {
              provinceName: 'province',
              cityName: 'city',
              countryName: null,
              initialProvince: p.province,
              initialCity: p.city,
              initialCountry: p.country,
            });
          }
          document.getElementById('edit-prof-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            try {
              const payload = Object.fromEntries(new FormData(e.target).entries());
              const fileInput = document.getElementById('avatar-file-input');
              if (fileInput?.files?.length > 0) {
                toast('Mengunggah & mengonversi foto ke JPEG...');
                const up = await api.uploadImage(fileInput.files[0]);
                payload.avatar_url = up.url;
              }
              const updated = await api.put('/profile', payload);
              if (isMe) setState({ user: updated });
              toast('Profil diperbarui');
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    });

    function openTahfizhModal(existing = null) {
      openModal(
        existing ? 'Sunting Riwayat Hafalan / Sanad' : 'Tambah Riwayat Hafalan / Sanad',
        `<form id="tahfizh-form" class="form-grid">
          <div class="field"><label>Kategori</label>
            <select name="category">
              <option value="tahfizh_quran" ${existing?.category === 'tahfizh_quran' ? 'selected' : ''}>Tahfizh Al-Qur'an</option>
              <option value="sanad_quran" ${existing?.category === 'sanad_quran' ? 'selected' : ''}>Sanad Al-Qur'an</option>
              <option value="sanad_kitab" ${existing?.category === 'sanad_kitab' ? 'selected' : ''}>Sanad Kitab</option>
              <option value="qiraat" ${existing?.category === 'qiraat' ? 'selected' : ''}>Qira'at</option>
            </select>
          </div>
          <div class="field"><label>Judul / Keterangan</label><input name="title" required value="${escapeHtml(existing?.title || '')}" placeholder="Hafal 30 Juz Mutqin / Sanad Jazariyah" /></div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Jumlah Juz</label><input type="number" name="juz_count" value="${existing?.juz_count ?? ''}" /></div>
            <div class="field" style="flex:1;"><label>Tahun</label><input type="number" name="year_obtained" value="${existing?.year_obtained ?? ''}" /></div>
          </div>
          <div class="field"><label>Guru / Syaikh</label><input name="teacher_name" value="${escapeHtml(existing?.teacher_name || '')}" /></div>
          <button type="submit" class="btn">Simpan</button>
        </form>`,
        (close) => {
          document.getElementById('tahfizh-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            const data = Object.fromEntries(new FormData(e.target).entries());
            data.juz_count = data.juz_count ? Number(data.juz_count) : null;
            data.year_obtained = data.year_obtained ? Number(data.year_obtained) : null;
            try {
              if (existing) {
                await api.put(`/profile/tahfizh-sanad/${existing.id}`, data);
                toast('Riwayat tahfizh/sanad diperbarui');
              } else {
                await api.post('/profile/tahfizh-sanad', data);
                toast('Riwayat tahfizh/sanad ditambahkan');
              }
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    }

    function openExperienceModal(existing = null) {
      openModal(
        existing ? 'Sunting Riwayat Pengabdian / Profesi' : 'Tambah Riwayat Pengabdian / Profesi',
        `<form id="exp-form" class="form-grid">
          <div class="field"><label>Jabatan / Peran</label><input name="role_title" required value="${escapeHtml(existing?.role_title || '')}" /></div>
          <div class="field"><label>Lembaga / Instansi</label><input name="organization_name" required value="${escapeHtml(existing?.organization_name || '')}" /></div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Kategori</label>
              <select name="category">
                <option value="mengajar" ${existing?.category === 'mengajar' ? 'selected' : ''}>Mengajar</option>
                <option value="pengabdian" ${existing?.category === 'pengabdian' ? 'selected' : ''}>Pengabdian</option>
                <option value="dakwah" ${existing?.category === 'dakwah' ? 'selected' : ''}>Dakwah</option>
                <option value="profesional" ${existing?.category === 'profesional' ? 'selected' : ''}>Profesional</option>
                <option value="struktural" ${existing?.category === 'struktural' ? 'selected' : ''}>Struktural</option>
              </select>
            </div>
            <div class="field" style="flex:1;"><label>Tahun Mulai</label><input type="number" name="start_year" required value="${existing?.start_year ?? 2022}" /></div>
          </div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Tahun Selesai (Opsional)</label><input type="number" name="end_year" value="${existing?.end_year ?? ''}" /></div>
            <div class="field" style="flex:1;"><label>Kota</label><input name="city" value="${escapeHtml(existing?.city || '')}" /></div>
          </div>
          <button type="submit" class="btn">Simpan</button>
        </form>`,
        (close) => {
          attachCityDatalist(document.querySelector('#exp-form input[name="city"]'));
          document.getElementById('exp-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            const data = Object.fromEntries(new FormData(e.target).entries());
            data.start_year = Number(data.start_year);
            data.end_year = data.end_year ? Number(data.end_year) : null;
            data.is_current = !data.end_year;
            try {
              if (existing) {
                await api.put(`/profile/experiences/${existing.id}`, data);
                toast('Pengalaman diperbarui');
              } else {
                await api.post('/profile/experiences', data);
                toast('Pengalaman ditambahkan');
              }
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    }

    function openEducationModal(existing = null) {
      openModal(
        existing ? 'Sunting Pendidikan Lanjut' : 'Tambah Pendidikan Lanjut',
        `<form id="edu-form" class="form-grid">
          <div class="field"><label>Nama Universitas / Ma'had Aly</label><input name="institution_name" required value="${escapeHtml(existing?.institution_name || '')}" /></div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Jenjang</label><input name="degree" required value="${escapeHtml(existing?.degree || '')}" placeholder="S1 / S2 / Lc" /></div>
            <div class="field" style="flex:1;"><label>Bidang Studi</label><input name="field_of_study" required value="${escapeHtml(existing?.field_of_study || '')}" /></div>
          </div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Negara</label><input name="country" value="${escapeHtml(existing?.country || 'Indonesia')}" /></div>
            <div class="field" style="flex:1;"><label>Tahun Masuk</label><input type="number" name="start_year" required value="${existing?.start_year ?? 2020}" /></div>
          </div>
          <div class="field"><label>Tahun Lulus (Kosongkan jika masih aktif)</label><input type="number" name="end_year" value="${existing?.end_year ?? ''}" /></div>
          <button type="submit" class="btn">Simpan</button>
        </form>`,
        (close) => {
          document.getElementById('edu-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            const data = Object.fromEntries(new FormData(e.target).entries());
            data.start_year = Number(data.start_year);
            data.end_year = data.end_year ? Number(data.end_year) : null;
            data.is_current = !data.end_year;
            try {
              if (existing) {
                await api.put(`/profile/educations/${existing.id}`, data);
                toast('Pendidikan diperbarui');
              } else {
                await api.post('/profile/educations', data);
                toast('Pendidikan ditambahkan');
              }
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    }

    document.getElementById('add-tahfizh-btn')?.addEventListener('click', () => openTahfizhModal(null));
    document.getElementById('add-exp-btn')?.addEventListener('click', () => openExperienceModal(null));
    document.getElementById('add-edu-btn')?.addEventListener('click', () => openEducationModal(null));

    document.getElementById('add-skill-btn')?.addEventListener('click', () => {
      openModal(
        'Tambah Keahlian',
        `<form id="skill-form" class="form-grid">
          <div class="field"><label>Nama Keahlian</label><input name="skill_name" required placeholder="Tahfizh / Bahasa Arab / Manajemen" /></div>
          <div class="field"><label>Tingkat</label>
            <select name="proficiency">
              <option value="menengah">Menengah</option>
              <option value="mahir">Mahir</option>
              <option value="ahli">Ahli</option>
              <option value="dasar">Dasar</option>
            </select>
          </div>
          <button type="submit" class="btn">Simpan</button>
        </form>`,
        (close) => {
          document.getElementById('skill-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            try {
              await api.post('/profile/skills', Object.fromEntries(new FormData(e.target).entries()));
              toast('Keahlian ditambahkan');
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    });
  }

  load();
}
