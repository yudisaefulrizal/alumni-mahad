import { api } from '../api.js';
import { state } from '../state.js';
import { escapeHtml, openModal, toast } from '../components/ui.js';
import { navigate } from '../router.js';

export async function renderNetworkView(container) {
  let activeTab = 'connections';

  async function load() {
    container.innerHTML = `<div class="card muted">Memuat jejaring &amp; mentorship...</div>`;
    if (activeTab === 'connections') {
      const conns = await api.get('/network/connections');
      renderConnections(conns);
    } else {
      const [offers, myReqs] = await Promise.all([
        api.get('/mentorships'),
        api.get('/mentorships/my-requests'),
      ]);
      renderMentorships(offers, myReqs);
    }
  }

  function renderConnections(conns) {
    const incoming = conns.filter((c) => c.status === 'pending' && c.is_incoming === 1);
    const accepted = conns.filter((c) => c.status === 'accepted');

    container.innerHTML = `
      <div class="card">
        <div class="tabs" style="margin-bottom:0.5rem;">
          <button class="tab-btn active" id="net-tab-conn">Jejaring Koneksi (${accepted.length})</button>
          <button class="tab-btn" id="net-tab-mentor">Program Mentorship</button>
        </div>
        <div class="privacy-box">
          Koneksi &amp; mentorship hanya menghubungkan sesama ${escapeHtml(state.user?.gender || '')} sesuai adab komunitas Ma'had.
        </div>
      </div>

      ${
        incoming.length > 0
          ? `<div class="card stack">
              <h3 class="card-title">Permintaan Koneksi Masuk</h3>
              ${incoming
                .map(
                  (c) => `
                <div class="list-item row-between">
                  <div>
                    <strong>${escapeHtml(c.peer_name)}</strong> · Angkatan ${c.peer_graduation_year}
                    <div class="muted">${escapeHtml(c.peer_headline)}</div>
                  </div>
                  <div class="row">
                    <button class="btn btn-sm accept-conn-btn" data-id="${escapeHtml(c.id)}">Terima</button>
                    <button class="btn btn-secondary btn-sm reject-conn-btn" data-id="${escapeHtml(c.id)}">Tolak</button>
                  </div>
                </div>`,
                )
                .join('')}
            </div>`
          : ''
      }

      <div class="card stack">
        <h3 class="card-title">Koneksi Terhubung</h3>
        ${
          accepted.length === 0
            ? `<span class="muted">Belum ada koneksi terhubung. Kunjungi Direktori Alumni untuk menjalin silaturahmi.</span>`
            : accepted
                .map(
                  (c) => `
              <div class="list-item row-between">
                <div>
                  <strong>${escapeHtml(c.peer_name)}</strong> · Angkatan ${c.peer_graduation_year}
                  <div class="muted">${escapeHtml(c.peer_headline)} · ${escapeHtml(c.peer_city)}</div>
                </div>
                <button class="btn btn-secondary btn-sm view-peer-btn" data-id="${escapeHtml(c.peer_id)}">Profil</button>
              </div>`,
                )
                .join('')
        }
      </div>
    `;

    bindTabs();
    container.querySelectorAll('.accept-conn-btn').forEach((b) =>
      b.addEventListener('click', () => respondConn(b.dataset.id, 'accepted')),
    );
    container.querySelectorAll('.reject-conn-btn').forEach((b) =>
      b.addEventListener('click', () => respondConn(b.dataset.id, 'rejected')),
    );
    container.querySelectorAll('.view-peer-btn').forEach((b) =>
      b.addEventListener('click', () => navigate(`/alumni/${b.dataset.id}`)),
    );
  }

  async function respondConn(id, status) {
    try {
      await api.put(`/network/connections/${id}`, { status });
      toast(`Permintaan koneksi ${status}`);
      load();
    } catch (err) {
      toast(err.message, true);
    }
  }

  function renderMentorships(offers, myReqs) {
    container.innerHTML = `
      <div class="card row-between">
        <div class="tabs" style="margin:0; border:none; padding:0;">
          <button class="tab-btn" id="net-tab-conn">Jejaring Koneksi</button>
          <button class="tab-btn active" id="net-tab-mentor">Program Mentorship</button>
        </div>
        <button class="btn btn-sm" id="open-mentor-btn">+ Buka Sesi Mentorship</button>
      </div>

      <div class="card stack">
        <h3 class="card-title">Mentor Alumni Tersedia (${escapeHtml(state.user?.gender || '')})</h3>
        ${
          offers.length === 0
            ? `<span class="muted">Belum ada sesi mentorship terbuka saat ini.</span>`
            : offers
                .map(
                  (m) => `
              <div class="list-item stack">
                <div class="row-between">
                  <div>
                    <strong>${escapeHtml(m.title)}</strong>
                    <span class="badge success">${escapeHtml(m.topic_category.replace(/_/g, ' '))}</span>
                  </div>
                  <button class="btn btn-sm req-mentor-btn" data-id="${escapeHtml(m.id)}">Ajukan Bimbingan</button>
                </div>
                <div class="muted">Mentor: ${escapeHtml(m.mentor_name)} (Angkatan ${m.mentor_graduation_year}) · Kuota ${m.max_mentees}</div>
                <p style="margin:0;">${escapeHtml(m.description)}</p>
              </div>`,
                )
                .join('')
        }
      </div>

      <div class="card stack">
        <h3 class="card-title">Riwayat Pengajuan Bimbingan</h3>
        ${
          myReqs.length === 0
            ? `<span class="muted">Belum ada pengajuan mentorship.</span>`
            : myReqs
                .map(
                  (r) => `
              <div class="list-item">
                <strong>${escapeHtml(r.offer_title)}</strong> <span class="badge">${escapeHtml(r.status)}</span>
                <div class="muted">Mentor: ${escapeHtml(r.mentor_name)} · Mentee: ${escapeHtml(r.mentee_name)}</div>
                <div>${escapeHtml(r.goal_statement)}</div>
              </div>`,
                )
                .join('')
        }
      </div>
    `;

    bindTabs();
    document.getElementById('open-mentor-btn')?.addEventListener('click', () => {
      openModal(
        'Buka Sesi Mentorship Alumni',
        `<form id="mentor-form" class="form-grid">
          <div class="field"><label>Kategori Bimbingan</label>
            <select name="topic_category">
              <option value="studi_lanjut">Studi Lanjut</option>
              <option value="tahfizh_sanad">Tahfizh &amp; Sanad</option>
              <option value="karier_dakwah">Karier Dakwah &amp; Pengajaran</option>
              <option value="karier_profesional">Karier Profesional</option>
            </select>
          </div>
          <div class="field"><label>Judul Sesi</label><input name="title" required /></div>
          <div class="field"><label>Kuota Mentee</label><input type="number" name="max_mentees" value="3" min="1" max="20" /></div>
          <div class="field"><label>Deskripsi Bimbingan</label><textarea name="description" required></textarea></div>
          <button type="submit" class="btn">Terbitkan</button>
        </form>`,
        (close) => {
          document.getElementById('mentor-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            const data = Object.fromEntries(new FormData(e.target).entries());
            data.max_mentees = Number(data.max_mentees);
            try {
              await api.post('/mentorships', data);
              toast('Penawaran mentorship dibuka');
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    });

    container.querySelectorAll('.req-mentor-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        openModal(
          'Ajukan Bimbingan Mentorship',
          `<form id="req-mentor-form" class="form-grid">
            <div class="field"><label>Tujuan &amp; Harapan Bimbingan</label><textarea name="goal_statement" required placeholder="Ceritakan target studi atau pengabdian Anda..."></textarea></div>
            <button type="submit" class="btn">Kirim Pengajuan</button>
          </form>`,
          (close) => {
            document.getElementById('req-mentor-form')?.addEventListener('submit', async (e) => {
              e.preventDefault();
              try {
                await api.post(`/mentorships/${btn.dataset.id}/request`, {
                  goal_statement: new FormData(e.target).get('goal_statement'),
                });
                toast('Pengajuan mentorship terkirim');
                close();
                load();
              } catch (err) {
                toast(err.message, true);
              }
            });
          },
        );
      });
    });
  }

  function bindTabs() {
    document.getElementById('net-tab-conn')?.addEventListener('click', () => {
      activeTab = 'connections';
      load();
    });
    document.getElementById('net-tab-mentor')?.addEventListener('click', () => {
      activeTab = 'mentorships';
      load();
    });
  }

  load();
}
