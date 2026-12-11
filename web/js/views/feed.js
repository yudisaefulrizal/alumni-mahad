import { api } from '../api.js';
import { state } from '../state.js';
import { avatarHtml, escapeHtml, genderBadge, openModal, toast } from '../components/ui.js';
import { navigate } from '../router.js';

const CATEGORY_LABELS = {
  wawasan: 'Wawasan',
  catatan_kajian: 'Catatan Kajian',
  kabar_studi: 'Kabar Studi',
  kiprah_dakwah: 'Kiprah Dakwah',
  lowongan: 'Lowongan',
  agenda: 'Agenda',
  tanya_jawab: 'Tanya Jawab',
};

export async function renderFeedView(container) {
  let activeCategory = '';

  async function load() {
    container.innerHTML = `<div class="card muted">Memuat linimasa kabar &amp; wawasan...</div>`;
    try {
      const qs = activeCategory ? `?category=${encodeURIComponent(activeCategory)}` : '';
      const posts = await api.get(`/feed${qs}`);
      render(posts);
    } catch (err) {
      container.innerHTML = `<div class="card muted">Gagal memuat linimasa: ${escapeHtml(err.message)}</div>`;
    }
  }

  function render(posts) {
    container.innerHTML = `
      <div class="card">
        <div class="row" style="gap:0.75rem; flex-wrap:nowrap;">
          ${avatarHtml(state.user?.full_name || '', state.user?.gender || 'ikhwan', state.user?.avatar_url || '')}
          <button
            type="button"
            id="open-create-post-btn"
            style="flex:1; display:flex; align-items:center; gap:0.55rem; text-align:left; padding:0.7rem 1rem; border-radius:999px; border:1px solid var(--brand-border); background:var(--bg-subtle); color:var(--text-secondary); font-family:inherit; font-size:0.9rem; font-weight:500; cursor:pointer;"
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" style="width:17px; height:17px; flex-shrink:0; color:var(--brand-primary);">
              <path d="M12 20h9"/>
              <path d="M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4Z"/>
            </svg>
            <span>Bagikan wawasan, kajian, lowongan, atau agenda...</span>
          </button>
        </div>
      </div>

      <div class="card">
        <div class="tabs" style="margin-bottom:0;">
          <button class="tab-btn ${activeCategory === '' ? 'active' : ''}" data-cat="">Semua</button>
          ${Object.entries(CATEGORY_LABELS)
            .map(
              ([k, label]) =>
                `<button class="tab-btn ${activeCategory === k ? 'active' : ''}" data-cat="${k}">${label}</button>`,
            )
            .join('')}
        </div>
      </div>

      <div id="feed-list" class="stack">
        ${
          posts.length === 0
            ? `<div class="card muted">Belum ada kiriman pada kategori ini. Jadilah yang pertama berbagi faidah.</div>`
            : posts
                .map(
                  (p) => `
          <article class="card stack" data-post-id="${escapeHtml(p.id)}">
            <div class="row-between">
              <div class="row">
                ${avatarHtml(p.author_name, p.author_gender, p.author_avatar_url)}
                <div>
                  <div class="row">
                    <a href="/alumni/${encodeURIComponent(p.author_id)}" class="author-link" data-id="${escapeHtml(p.author_id)}" style="font-weight:700; color:var(--text-primary); text-decoration:none;">
                      ${escapeHtml(p.author_name)}
                    </a>
                    ${genderBadge(p.author_gender)}
                    <span class="badge">Angkatan ${p.author_graduation_year}</span>
                  </div>
                  <div class="muted">${escapeHtml(p.author_headline || '')} · ${escapeHtml(p.created_at)}</div>
                </div>
              </div>
              <span class="badge success">${escapeHtml(CATEGORY_LABELS[p.category] || p.category)}</span>
            </div>
            <div>
              <h4 style="margin:0 0 0.35rem;">${escapeHtml(p.title)}</h4>
              <p style="margin:0; white-space:pre-line;">${escapeHtml(p.content)}</p>
              ${p.image_url ? `<img src="${escapeHtml(p.image_url)}" alt="${escapeHtml(p.title)}" class="post-image" loading="lazy" />` : ''}
              ${p.tags ? `<div class="muted" style="margin-top:0.4rem;">#${escapeHtml(p.tags)}</div>` : ''}
            </div>
            <div class="row">
              <button class="btn btn-secondary btn-sm like-btn" data-id="${escapeHtml(p.id)}">
                ${p.liked_by_me ? '★ Diapresiasi' : '☆ Apresiasi'} (${p.likes_count})
              </button>
              <button class="btn btn-secondary btn-sm toggle-comments-btn" data-id="${escapeHtml(p.id)}">
                Komentar (${p.comments_count})
              </button>
              ${
                p.author_id !== state.user?.id
                  ? `<button class="btn btn-secondary btn-sm report-btn" data-id="${escapeHtml(p.id)}" ${p.reported_by_me ? 'disabled' : ''}>
                      ${p.reported_by_me ? 'Dilaporkan' : 'Laporkan'}
                    </button>`
                  : ''
              }
            </div>
            <div class="comments-box stack" id="comments-${escapeHtml(p.id)}" style="display:none; border-top:1px solid var(--bg-subtle); padding-top:0.6rem;"></div>
          </article>
        `,
                )
                .join('')
        }
      </div>
    `;

    document.getElementById('open-create-post-btn')?.addEventListener('click', () => {
      openModal(
        'Bagikan Wawasan atau Kabar Kiprah',
        `<form id="post-form" class="form-grid">
          <div class="field">
            <label>Kategori</label>
            <select name="category" required>
              <option value="wawasan">Wawasan Keilmuan</option>
              <option value="catatan_kajian">Catatan Kajian</option>
              <option value="kabar_studi">Kabar Studi Lanjut</option>
              <option value="kiprah_dakwah">Kiprah Dakwah &amp; Pengajaran</option>
              <option value="lowongan">Info Lowongan Pengajar / Dai</option>
              <option value="agenda">Agenda Kajian, Dauroh &amp; Reuni</option>
              <option value="tanya_jawab">Tanya Jawab</option>
            </select>
          </div>
          <div class="field">
            <label>Judul</label>
            <input type="text" name="title" required placeholder="Judul ringkas tulisan..." />
          </div>
          <div class="field">
            <label>Isi Tulisan</label>
            <textarea name="content" required rows="5" placeholder="Tulis faidah ilmu, catatan kajian, atau kabar pengabdian Anda..."></textarea>
          </div>
          <div class="field">
            <label>Tag (Opsional)</label>
            <input type="text" name="tags" placeholder="Misal: tahfizh, beasiswa" />
          </div>
          <div class="row-between">
            <label class="btn btn-secondary btn-sm" style="cursor:pointer;">
              <span>+ Lampirkan Foto</span>
              <input type="file" id="post-image-input" accept="image/*" style="display:none;" />
            </label>
            <button type="submit" class="btn">Terbitkan</button>
          </div>
          <div id="post-image-name" class="muted" style="display:none;"></div>
        </form>`,
        (close) => {
          document.getElementById('post-image-input')?.addEventListener('change', (e) => {
            const nameBox = document.getElementById('post-image-name');
            const file = e.target.files?.[0];
            if (nameBox && file) {
              nameBox.style.display = 'block';
              nameBox.textContent = `Foto dipilih: ${file.name} (otomatis skala maks 1920px & JPEG)`;
            }
          });

          document.getElementById('post-form')?.addEventListener('submit', async (e) => {
            e.preventDefault();
            const payload = Object.fromEntries(new FormData(e.target).entries());
            try {
              const imgInput = document.getElementById('post-image-input');
              if (imgInput?.files?.length > 0) {
                toast('Mengunggah & mengonversi foto ke JPEG...');
                const up = await api.uploadImage(imgInput.files[0]);
                payload.image_url = up.url;
              }
              await api.post('/feed', payload);
              toast('Tulisan berhasil diterbitkan');
              close();
              load();
            } catch (err) {
              toast(err.message, true);
            }
          });
        },
      );
    });

    container.querySelectorAll('.tab-btn[data-cat]').forEach((btn) => {
      btn.addEventListener('click', () => {
        activeCategory = btn.dataset.cat;
        load();
      });
    });

    container.querySelectorAll('.author-link').forEach((a) => {
      a.addEventListener('click', (e) => {
        e.preventDefault();
        navigate(`/alumni/${a.dataset.id}`);
      });
    });

    container.querySelectorAll('.like-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          await api.post(`/feed/${btn.dataset.id}/like`, {});
          load();
        } catch (err) {
          toast(err.message, true);
        }
      });
    });

    container.querySelectorAll('.report-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        openModal(
          'Laporkan Kiriman',
          `<form id="report-post-form" class="form-grid">
            <p class="muted" style="margin:0;">Kiriman yang menerima lebih dari 3 laporan dari alumni akan dihapus secara otomatis.</p>
            <div class="field">
              <label>Alasan Laporan (Opsional)</label>
              <textarea name="reason" placeholder="Misal: informasi tidak akurat, promosi jualan, atau kurang sesuai adab komunitas..."></textarea>
            </div>
            <button type="submit" class="btn">Kirim Laporan</button>
          </form>`,
          (close) => {
            document.getElementById('report-post-form')?.addEventListener('submit', async (e) => {
              e.preventDefault();
              try {
                const res = await api.post(`/feed/${btn.dataset.id}/report`, {
                  reason: new FormData(e.target).get('reason') || '',
                });
                toast(res.message);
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

    container.querySelectorAll('.toggle-comments-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const box = document.getElementById(`comments-${btn.dataset.id}`);
        if (!box) return;
        if (box.style.display === 'none') {
          box.style.display = 'flex';
          await loadComments(btn.dataset.id, box);
        } else {
          box.style.display = 'none';
        }
      });
    });
  }

  async function loadComments(postId, box) {
    box.innerHTML = `<span class="muted">Memuat komentar...</span>`;
    try {
      const comments = await api.get(`/feed/${postId}/comments`);
      box.innerHTML = `
        ${comments
          .map(
            (c) => `
          <div style="font-size:0.88rem; background:var(--bg-subtle); padding:0.5rem 0.7rem; border-radius:8px;">
            <strong>${escapeHtml(c.author_name)}</strong> ${genderBadge(c.author_gender)}
            <span class="muted">· ${escapeHtml(c.created_at)}</span>
            <div>${escapeHtml(c.content)}</div>
          </div>
        `,
          )
          .join('')}
        <form class="row comment-form" data-id="${escapeHtml(postId)}">
          <input type="text" name="content" required placeholder="Tulis komentar yang santun..." style="flex:1; padding:0.42rem 0.65rem; border:1px solid var(--brand-border); border-radius:6px;" />
          <button type="submit" class="btn btn-sm">Kirim</button>
        </form>
      `;
      box.querySelector('.comment-form')?.addEventListener('submit', async (e) => {
        e.preventDefault();
        const content = new FormData(e.target).get('content');
        try {
          await api.post(`/feed/${postId}/comments`, { content });
          await loadComments(postId, box);
        } catch (err) {
          toast(err.message, true);
        }
      });
    } catch (err) {
      box.innerHTML = `<span class="muted">${escapeHtml(err.message)}</span>`;
    }
  }

  load();
}
