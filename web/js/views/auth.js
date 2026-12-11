import { api } from '../api.js';
import { setState } from '../state.js';
import { toast } from '../components/ui.js';
import { mountRegionPicker } from '../components/region-picker.js';

export function renderAuthView(container, onAuthenticated) {
  let mode = 'login';

  function render() {
    container.innerHTML = `
      <div class="auth-wrapper card">
        <div class="row" style="margin-bottom:0.85rem;">
          <img src="/assets/logo-al-yusro.png" alt="Logo Alumni AL Yusro" style="height:52px; width:auto; border-radius:8px; object-fit:contain;" />
          <div>
            <h2 style="margin:0; font-size:1.2rem;">Alumni AL Yusro</h2>
            <p class="muted" style="margin:0;">Jejaring profesional, keilmuan, dan pengabdian alumni</p>
          </div>
        </div>
        <div class="tabs">
          <button class="tab-btn ${mode === 'login' ? 'active' : ''}" id="tab-login">Masuk</button>
          <button class="tab-btn ${mode === 'register' ? 'active' : ''}" id="tab-register">Daftar</button>
        </div>
        ${
          mode === 'login'
            ? `
          <form id="auth-form" class="form-grid">
            <div class="field">
              <label>Email</label>
              <input type="email" name="email" required placeholder="nama@email.com" />
            </div>
            <div class="field">
              <label>Kata Sandi</label>
              <input type="password" name="password" required placeholder="Minimal 8 karakter" />
            </div>
            <button type="submit" class="btn">Masuk ke Portal</button>
          </form>
        `
            : `
          <form id="auth-form" class="form-grid">
            <div class="privacy-box">
              Sistem menerapkan adab &amp; privasi komunitas Ma'had: kontak pribadi dan interaksi koneksi/mentorship dijaga ketat sesama jenis (Ikhwan/Akhwat).
            </div>
            <div class="field">
              <label>Nama Lengkap</label>
              <input type="text" name="full_name" required placeholder="Ustadz Ahmad Fauzan" />
            </div>
            <div class="field">
              <label>Email</label>
              <input type="email" name="email" required placeholder="ahmad@email.com" />
            </div>
            <div class="field">
              <label>Kata Sandi</label>
              <input type="password" name="password" required minlength="8" />
            </div>
            <div class="row">
              <div class="field" style="flex:1;">
                <label>Jenis Kelamin (Adab)</label>
                <select name="gender" required>
                  <option value="ikhwan">Ikhwan</option>
                  <option value="akhwat">Akhwat</option>
                </select>
              </div>
              <div class="field" style="flex:1;">
                <label>Angkatan Kelulusan</label>
                <input type="number" name="graduation_year" required value="2020" min="1980" max="2035" />
              </div>
            </div>
            <div id="reg-region-picker"></div>
            <div class="field">
              <label>Lembaga / Profesi Saat Ini</label>
              <input type="text" name="current_institution" placeholder="Ma'had / Sekolah / Instansi" />
            </div>
            <label style="display:flex; align-items:flex-start; gap:0.5rem; font-size:0.84rem; color:var(--text-secondary); cursor:pointer;">
              <input type="checkbox" name="accepted_privacy_policy" value="true" required style="margin-top:0.2rem; width:auto;" />
              <span>Saya telah membaca dan menyetujui <a href="/privacy-policy" target="_blank" style="color:var(--brand-primary); font-weight:600;">Kebijakan Privasi &amp; Ketentuan Komunitas</a> Alumni AL Yusro.</span>
            </label>
            <button type="submit" class="btn">Daftar &amp; Masuk</button>
          </form>
        `
        }
      </div>
    `;

    document.getElementById('tab-login')?.addEventListener('click', () => {
      mode = 'login';
      render();
    });
    document.getElementById('tab-register')?.addEventListener('click', () => {
      mode = 'register';
      render();
    });

    if (mode === 'register') {
      const rp = document.getElementById('reg-region-picker');
      if (rp) mountRegionPicker(rp, { provinceName: 'province', cityName: 'city', countryName: 'country' });
    }

    document.getElementById('auth-form')?.addEventListener('submit', async (e) => {
      e.preventDefault();
      const fd = new FormData(e.target);
      const payload = Object.fromEntries(fd.entries());
      if (payload.graduation_year) {
        payload.graduation_year = Number(payload.graduation_year);
      }
      if (mode === 'register') {
        payload.accepted_privacy_policy = fd.get('accepted_privacy_policy') === 'true';
        if (!payload.accepted_privacy_policy) {
          toast('Anda wajib menyetujui Kebijakan Privasi & Ketentuan Komunitas', true);
          return;
        }
      }
      try {
        const res = await api.post(mode === 'login' ? '/auth/login' : '/auth/register', payload);
        setState({ user: res.user });
        toast(mode === 'login' ? 'Ahlan wa sahlan!' : 'Pendaftaran alumni berhasil!');
        onAuthenticated();
      } catch (err) {
        toast(err.message, true);
      }
    });
  }

  render();
}
