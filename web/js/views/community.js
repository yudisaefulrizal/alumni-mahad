import { api } from '../api.js';
import { state } from '../state.js';
import { escapeHtml, openModal, toast } from '../components/ui.js';

export async function renderCommunityView(container) {
  let activeTab = 'forums';
  let selectedRoom = null;

  async function load() {
    container.innerHTML = `<div class="card muted">Memuat ruang komunitas...</div>`;
    if (activeTab === 'forums') {
      const rooms = await api.get('/forums/rooms');
      if (!selectedRoom && rooms.length > 0) selectedRoom = rooms[0];
      const threads = selectedRoom ? await api.get(`/forums/rooms/${selectedRoom.id}/threads`) : [];
      renderForums(rooms, threads);
    } else if (activeTab === 'announcements') {
      const items = await api.get('/announcements');
      renderAnnouncements(items);
    } else {
      const [programs, surveys] = await Promise.all([
        api.get('/mahad-programs'),
        api.get('/surveys/my'),
      ]);
      renderProgramsAndSurvey(programs, surveys);
    }
  }

  function tabsHtml() {
    return `
      <div class="tabs" style="margin:0; border:none; padding:0;">
        <button class="tab-btn ${activeTab === 'forums' ? 'active' : ''}" id="com-tab-forums">Forum Wilayah &amp; Minat</button>
        <button class="tab-btn ${activeTab === 'announcements' ? 'active' : ''}" id="com-tab-news">Kabar Ma'had &amp; Duka</button>
        <button class="tab-btn ${activeTab === 'programs' ? 'active' : ''}" id="com-tab-prog">Program Ma'had &amp; Survei</button>
      </div>
    `;
  }

  function bindTabs() {
    document.getElementById('com-tab-forums')?.addEventListener('click', () => {
      activeTab = 'forums';
      load();
    });
    document.getElementById('com-tab-news')?.addEventListener('click', () => {
      activeTab = 'announcements';
      load();
    });
    document.getElementById('com-tab-prog')?.addEventListener('click', () => {
      activeTab = 'programs';
      load();
    });
  }

  function renderForums(rooms, threads) {
    container.innerHTML = `
      <div class="card">${tabsHtml()}</div>
      <div class="card stack">
        <div class="row-between">
          <h3 class="card-title" style="margin:0;">Pilih Ruang Diskusi</h3>
          ${selectedRoom ? `<button class="btn btn-sm" id="new-thread-btn">+ Topik Baru</button>` : ''}
        </div>
        <div class="row">
          ${rooms
            .map(
              (r) => `
            <button class="btn btn-sm ${selectedRoom?.id === r.id ? '' : 'btn-secondary'} room-btn" data-id="${escapeHtml(r.id)}">
              ${escapeHtml(r.name)} (${r.threads_count})
            </button>`,
            )
            .join('')}
        </div>
        ${selectedRoom ? `<p class="muted" style="margin:0;">${escapeHtml(selectedRoom.description)}</p>` : ''}
      </div>

      <div class="stack">
        ${
          threads.length === 0
            ? `<div class="card muted">Belum ada topik diskusi di ruang ini.</div>`
            : threads
                .map(
                  (t) => `
          <div class="card stack">
            <div class="row-between">
              <strong>${escapeHtml(t.title)}</strong>
              <span class="badge">${t.replies_count} Balasan</span>
            </div>
            <div class="muted">${escapeHtml(t.author_name)} · ${escapeHtml(t.created_at)}</div>
            <p style="margin:0;">${escapeHtml(t.content)}</p>
            <div>
              <button class="btn btn-secondary btn-sm open-replies-btn" data-id="${escapeHtml(t.id)}">Lihat / Balas Diskusi</button>
            </div>
            <div id="replies-${escapeHtml(t.id)}" class="stack" style="display:none;"></div>
          </div>`,
                )
                .join('')
        }
      </div>
    `;

    bindTabs();
    container.querySelectorAll('.room-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        selectedRoom = rooms.find((r) => r.id === btn.dataset.id);
        load();
      });
    });

    document.getElementById('new-thread-btn')?.addEventListener('click', () => {
      openModal(
        `Topik Baru: ${selectedRoom.name}`,
        `<form id="thread-form" class="form-grid">
          <div class="field"><label>Judul Topik</label><input name="title" required /></div>
          <div class="field"><label>Isi Diskusi</label><textarea name="content" required></textarea></div>
          <button type="submit" class="btn">Terbitkan Topik</button>
        </form>`,
        (close) => {
          document.getElementById('thread-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            try {
              await api.post(
                `/forums/rooms/${selectedRoom.id}/threads`,
                Object.fromEntries(new FormData(e.target).entries()),
              );
              toast('Topik diskusi dibuat');
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    });

    container.querySelectorAll('.open-replies-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const box = document.getElementById(`replies-${btn.dataset.id}`);
        if (!box) return;
        if (box.style.display === 'none') {
          box.style.display = 'flex';
          const replies = await api.get(`/forums/threads/${btn.dataset.id}/replies`);
          box.innerHTML = `
            ${replies
              .map(
                (rp) => `
              <div style="background:var(--bg-subtle); padding:0.5rem 0.7rem; border-radius:8px; font-size:0.88rem;">
                <strong>${escapeHtml(rp.author_name)}</strong> <span class="muted">· ${escapeHtml(rp.created_at)}</span>
                <div>${escapeHtml(rp.content)}</div>
              </div>`,
              )
              .join('')}
            <form class="row reply-form" data-id="${escapeHtml(btn.dataset.id)}">
              <input name="content" required placeholder="Tulis balasan..." style="flex:1; padding:0.42rem 0.65rem; border:1px solid var(--brand-border); border-radius:6px;" />
              <button type="submit" class="btn btn-sm">Balas</button>
            </form>
          `;
          box.querySelector('.reply-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            try {
              await api.post(`/forums/threads/${btn.dataset.id}/replies`, {
                content: new FormData(e.target).get('content'),
              });
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        } else {
          box.style.display = 'none';
        }
      });
    });
  }

  function renderAnnouncements(items) {
    const canPublish = ['super_admin', 'admin_mahad', 'koordinator_angkatan'].includes(state.user?.role);
    container.innerHTML = `
      <div class="card row-between">
        ${tabsHtml()}
        ${canPublish ? `<button class="btn btn-sm" id="add-news-btn">+ Terbitkan Kabar</button>` : ''}
      </div>
      <div class="stack">
        ${
          items.length === 0
            ? `<div class="card muted">Belum ada kabar Ma'had, prestasi, atau berita duka.</div>`
            : items
                .map(
                  (a) => `
          <div class="card stack">
            <div class="row-between">
              <h4 style="margin:0;">${escapeHtml(a.title)}</h4>
              <span class="badge ${a.category === 'berita_duka' ? 'danger' : a.category === 'prestasi_alumni' ? 'success' : 'warn'}">
                ${escapeHtml(a.category.replace(/_/g, ' '))}
              </span>
            </div>
            <div class="muted">${escapeHtml(a.author_name)} · ${escapeHtml(a.published_at)}</div>
            <p style="margin:0; font-weight:600;">${escapeHtml(a.summary)}</p>
            <p style="margin:0; white-space:pre-line;">${escapeHtml(a.content)}</p>
          </div>`,
                )
                .join('')
        }
      </div>
    `;
    bindTabs();
    document.getElementById('add-news-btn')?.addEventListener('click', () => {
      openModal(
        'Terbitkan Kabar Ma\'had / Prestasi / Berita Duka',
        `<form id="news-form" class="form-grid">
          <div class="field"><label>Kategori</label>
            <select name="category">
              <option value="kabar_mahad">Kabar Ma'had</option>
              <option value="prestasi_alumni">Prestasi Alumni</option>
              <option value="berita_duka">Berita Duka</option>
            </select>
          </div>
          <div class="field"><label>Judul</label><input name="title" required /></div>
          <div class="field"><label>Ringkasan</label><input name="summary" required /></div>
          <div class="field"><label>Isi Lengkap</label><textarea name="content" required></textarea></div>
          <button type="submit" class="btn">Terbitkan</button>
        </form>`,
        (close) => {
          document.getElementById('news-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            try {
              await api.post('/announcements', Object.fromEntries(new FormData(e.target).entries()));
              toast('Kabar diterbitkan');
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

  function renderProgramsAndSurvey(programs, surveys) {
    container.innerHTML = `
      <div class="card">${tabsHtml()}</div>
      <div class="card stack">
        <h3 class="card-title" style="margin:0;">Info Program Resmi Ma'had (Read-Only)</h3>
        ${programs
          .map(
            (pr) => `
          <div class="list-item">
            <strong>${escapeHtml(pr.title)}</strong> <span class="badge success">${escapeHtml(pr.program_type.replace(/_/g, ' '))}</span>
            <p style="margin:0.25rem 0;">${escapeHtml(pr.description)}</p>
            <div class="muted">Jadwal: ${escapeHtml(pr.schedule_info || '-')} · Kontak Resmi: ${escapeHtml(pr.contact_official || '-')}</div>
          </div>`,
          )
          .join('')}
      </div>

      <div class="card stack">
        <h3 class="card-title" style="margin:0;">Survei Penelusuran Kiprah Alumni</h3>
        <form id="survey-form" class="form-grid">
          <div class="row">
            <div class="field" style="flex:1;"><label>Aktivitas Utama Saat Ini</label>
              <select name="current_activity">
                <option value="mengajar">Mengajar / Mudarris</option>
                <option value="dakwah">Dai / Pembina Umat</option>
                <option value="kuliah_lanjut">Studi Lanjut</option>
                <option value="profesional">Profesional / Instansi</option>
                <option value="wirausaha_pendidikan">Pendiri Lembaga Pendidikan</option>
                <option value="lainnya">Lainnya</option>
              </select>
            </div>
            <div class="field" style="flex:1;"><label>Nama Lembaga / Instansi</label><input name="institution_name" /></div>
          </div>
          <div class="row">
            <div class="field" style="flex:1;"><label>Kota</label><input name="city" /></div>
            <div class="field" style="flex:1;"><label>Jam Mengajar Al-Qur'an / Bulan</label><input type="number" name="monthly_teaching_hours" value="0" min="0" /></div>
          </div>
          <div class="field"><label>Masukan untuk Ma'had</label><textarea name="mahad_feedback" placeholder="Saran pengembangan kurikulum atau jaringan alumni..."></textarea></div>
          <button type="submit" class="btn">Kirim Survei Kiprah</button>
        </form>
        ${
          surveys.length > 0
            ? `<div class="muted">Anda telah mengisi survei sebanyak ${surveys.length} kali (terakhir: ${escapeHtml(surveys[0].submitted_at)}).</div>`
            : ''
        }
      </div>
    `;
    bindTabs();
    document.getElementById('survey-form')?.addEventListener('submit', async (e) => {
      e.preventDefault();
      const data = Object.fromEntries(new FormData(e.target).entries());
      data.monthly_teaching_hours = Number(data.monthly_teaching_hours || 0);
      data.is_teaching_quran = data.monthly_teaching_hours > 0;
      try {
        await api.post('/surveys', data);
        toast('Terima kasih! Survei kiprah alumni tersimpan.');
        load();
      } catch (err) {
        toast(err.message, true);
      }
    });
  }

  load();
}
