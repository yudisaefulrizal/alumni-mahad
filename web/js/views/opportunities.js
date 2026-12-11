import { api } from '../api.js';
import { escapeHtml, openModal, toast } from '../components/ui.js';
import { attachCityDatalist, mountRegionPicker } from '../components/region-picker.js';

export async function renderOpportunitiesView(container) {
  let activeTab = 'jobs';

  async function load() {
    container.innerHTML = `<div class="card muted">Memuat papan lowongan &amp; agenda...</div>`;
    if (activeTab === 'jobs') {
      const jobs = await api.get('/jobs');
      renderJobs(jobs);
    } else {
      const events = await api.get('/events');
      renderEvents(events);
    }
  }

  function renderJobs(jobs) {
    container.innerHTML = `
      <div class="card row-between">
        <div class="tabs" style="margin:0; border:none; padding:0;">
          <button class="tab-btn active" id="opp-tab-jobs">Lowongan Pengajar &amp; Dai</button>
          <button class="tab-btn" id="opp-tab-events">Agenda Kajian, Dauroh &amp; Reuni</button>
        </div>
        <button class="btn btn-sm" id="add-job-btn">+ Pasang Lowongan</button>
      </div>

      <div class="stack">
        ${
          jobs.length === 0
            ? `<div class="card muted">Belum ada lowongan pengajar/dai aktif saat ini.</div>`
            : jobs
                .map(
                  (j) => `
          <div class="card stack">
            <div class="row-between">
              <div>
                <h4 style="margin:0;">${escapeHtml(j.title)}</h4>
                <div class="muted">${escapeHtml(j.institution_name || j.poster_name)} · ${escapeHtml(j.location_city)} (${escapeHtml(j.work_mode)})</div>
              </div>
              <div class="row">
                <span class="badge success">${escapeHtml(j.role_type)}</span>
                <span class="badge">${escapeHtml(j.target_gender)}</span>
              </div>
            </div>
            <p style="margin:0;">${escapeHtml(j.description)}</p>
            <div class="muted"><strong>Kualifikasi:</strong> ${escapeHtml(j.qualifications)}</div>
            <div class="row-between">
              <span class="muted">Batas waktu: ${escapeHtml(j.deadline || 'Terbuka')}</span>
              <button class="btn btn-sm apply-job-btn" data-id="${escapeHtml(j.id)}">Ajukan Diri</button>
            </div>
          </div>`,
                )
                .join('')
        }
      </div>
    `;

    bindTabs();
    document.getElementById('add-job-btn')?.addEventListener('click', () => {
      openModal(
        'Pasang Lowongan Pengajar / Dai',
        `<form id="job-form" class="form-grid">
          <div class="field"><label>Judul Posisi</label><input name="title" required placeholder="Pengajar Tahfizh Putra" /></div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Jenis Peran</label>
              <select name="role_type">
                <option value="pengajar">Pengajar</option>
                <option value="muhaffizh">Muhaffizh</option>
                <option value="dai">Dai</option>
                <option value="staf_lembaga">Staf Lembaga</option>
                <option value="magang">Magang</option>
              </select>
            </div>
            <div class="field" style="flex:1;"><label>Khusus Gender</label>
              <select name="target_gender">
                <option value="ikhwan">Ikhwan</option>
                <option value="akhwat">Akhwat</option>
                <option value="keduanya">Keduanya</option>
              </select>
            </div>
          </div>
          <div id="job-region-picker"></div>
          <div class="field"><label>Kualifikasi</label><textarea name="qualifications" required></textarea></div>
          <div class="field"><label>Deskripsi Tugas</label><textarea name="description" required></textarea></div>
          <button type="submit" class="btn">Publikasikan Lowongan</button>
        </form>`,
        (close) => {
          const rp = document.getElementById('job-region-picker');
          if (rp) mountRegionPicker(rp, { provinceName: 'location_province', cityName: 'location_city', countryName: null, required: true });
          document.getElementById('job-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            try {
              await api.post('/jobs', Object.fromEntries(new FormData(e.target).entries()));
              toast('Lowongan dipublikasikan');
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    });

    container.querySelectorAll('.apply-job-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        openModal(
          'Pengajuan Diri Lowongan',
          `<form id="apply-job-form" class="form-grid">
            <div class="field"><label>Catatan Singkat &amp; Kesiapan</label><textarea name="cover_note" required></textarea></div>
            <button type="submit" class="btn">Kirim Pengajuan</button>
          </form>`,
          (close) => {
            document.getElementById('apply-job-form')?.addEventListener('submit', async (e) => {
              e.preventDefault();
              try {
                await api.post(`/jobs/${btn.dataset.id}/apply`, {
                  cover_note: new FormData(e.target).get('cover_note'),
                });
                toast('Pengajuan diri terkirim');
                close();
              } catch (err) {
                toast(err.message, true);
              }
            });
          },
        );
      });
    });
  }

  function renderEvents(events) {
    container.innerHTML = `
      <div class="card row-between">
        <div class="tabs" style="margin:0; border:none; padding:0;">
          <button class="tab-btn" id="opp-tab-jobs">Lowongan Pengajar &amp; Dai</button>
          <button class="tab-btn active" id="opp-tab-events">Agenda Kajian, Dauroh &amp; Reuni</button>
        </div>
        <button class="btn btn-sm" id="add-event-btn">+ Buat Agenda</button>
      </div>

      <div class="stack">
        ${
          events.length === 0
            ? `<div class="card muted">Belum ada agenda kajian atau reuni terjadwal.</div>`
            : events
                .map(
                  (ev) => `
          <div class="card stack">
            <div class="row-between">
              <div>
                <h4 style="margin:0;">${escapeHtml(ev.title)}</h4>
                <div class="muted">${escapeHtml(ev.event_type)} · ${escapeHtml(ev.start_time)} · ${escapeHtml(ev.location_name)}, ${escapeHtml(ev.city)}</div>
              </div>
              <span class="badge success">${ev.rsvp_count} Konfirmasi</span>
            </div>
            ${ev.speaker ? `<div class="muted"><strong>Pemateri:</strong> ${escapeHtml(ev.speaker)}</div>` : ''}
            <p style="margin:0;">${escapeHtml(ev.description)}</p>
            <div class="row-between">
              <span class="badge">${escapeHtml(ev.target_gender.replace(/_/g, ' '))}</span>
              <div class="row">
                <button class="btn btn-sm rsvp-btn" data-id="${escapeHtml(ev.id)}" data-status="hadir">
                  ${ev.my_rsvp_status === 'hadir' ? '✓ Hadir' : 'Konfirmasi Hadir'}
                </button>
                <button class="btn btn-secondary btn-sm rsvp-btn" data-id="${escapeHtml(ev.id)}" data-status="insyaallah">InsyaAllah</button>
              </div>
            </div>
          </div>`,
                )
                .join('')
        }
      </div>
    `;

    bindTabs();
    document.getElementById('add-event-btn')?.addEventListener('click', () => {
      openModal(
        'Buat Agenda Kajian / Dauroh / Reuni',
        `<form id="event-form" class="form-grid">
          <div class="field"><label>Judul Agenda</label><input name="title" required /></div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Jenis</label>
              <select name="event_type">
                <option value="kajian">Kajian</option>
                <option value="dauroh">Dauroh</option>
                <option value="reuni">Reuni</option>
                <option value="seminar">Seminar</option>
                <option value="halaqah">Halaqah</option>
              </select>
            </div>
            <div class="field" style="flex:1;"><label>Pemateri</label><input name="speaker" /></div>
          </div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Tempat</label><input name="location_name" required /></div>
            <div class="field" style="flex:1;"><label>Kota</label><input name="city" required /></div>
          </div>
          <div class="field"><label>Waktu Mulai</label><input name="start_time" required placeholder="2026-12-25 09:00" /></div>
          <div class="field"><label>Deskripsi</label><textarea name="description" required></textarea></div>
          <button type="submit" class="btn">Simpan Agenda</button>
        </form>`,
        (close) => {
          attachCityDatalist(document.querySelector('#event-form input[name="city"]'));
          document.getElementById('event-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            try {
              await api.post('/events', Object.fromEntries(new FormData(e.target).entries()));
              toast('Agenda ditambahkan');
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    });

    container.querySelectorAll('.rsvp-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          await api.post(`/events/${btn.dataset.id}/rsvp`, {
            attendance_status: btn.dataset.status,
          });
          toast('Kehadiran terkonfirmasi');
          load();
        } catch (err) {
          toast(err.message, true);
        }
      });
    });
  }

  function bindTabs() {
    document.getElementById('opp-tab-jobs')?.addEventListener('click', () => {
      activeTab = 'jobs';
      load();
    });
    document.getElementById('opp-tab-events')?.addEventListener('click', () => {
      activeTab = 'events';
      load();
    });
  }

  load();
}
