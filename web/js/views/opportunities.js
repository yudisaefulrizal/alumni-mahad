import { api } from '../api.js';
import { escapeHtml, openModal, toast } from '../components/ui.js';
import { attachCityDatalist } from '../components/region-picker.js';

export async function renderOpportunitiesView(container) {
  async function load() {
    container.innerHTML = `<div class="card muted">Memuat agenda kajian, dauroh &amp; reuni...</div>`;
    try {
      const events = await api.get('/events');
      renderEvents(events);
    } catch (err) {
      container.innerHTML = `<div class="card muted">Gagal memuat agenda: ${escapeHtml(err.message)}</div>`;
    }
  }

  function renderEvents(events) {
    container.innerHTML = `
      <div class="card row-between">
        <div>
          <h2 style="margin:0; font-size:1.15rem;">Agenda Kajian, Dauroh &amp; Reuni</h2>
          <p class="muted" style="margin:0.15rem 0 0;">Jadwal kegiatan alumni dan konfirmasi kehadiran</p>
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

  load();
}
