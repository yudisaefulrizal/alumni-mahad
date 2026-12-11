export function renderPrivacyPolicyView(container, onBack) {
  container.innerHTML = `
    <div class="card stack" style="max-width:820px; margin:0 auto;">
      <div class="row-between">
        <div>
          <h2 style="margin:0; font-size:1.3rem;">Kebijakan Privasi &amp; Ketentuan Komunitas</h2>
          <p class="muted" style="margin:0.2rem 0 0;">Portal Jejaring Profesional Alumni AL Yusro (Ma'had Tahfizh Al Yusro)</p>
        </div>
        ${
          onBack
            ? `<button class="btn btn-secondary btn-sm" id="privacy-back-btn">Kembali</button>`
            : `<a href="/" class="btn btn-secondary btn-sm">Beranda</a>`
        }
      </div>

      <div class="privacy-box">
        Dokumen ini menjelaskan bagaimana data alumni dikelola, dilindungi, dan dijaga sesuai adab syar'i serta etika komunitas Ma'had Tahfizh Al Yusro.
      </div>

      <div class="stack">
        <section>
          <h3 class="card-title">1. Data yang Dikumpulkan</h3>
          <p style="margin:0;">
            Portal hanya mengumpulkan data yang Anda berikan secara sukarela untuk keperluan silaturahmi keilmuan, pengabdian, dan jejaring profesional alumni, meliputi:
            nama lengkap, angkatan kelulusan, jenis kelamin (<code>ikhwan</code>/<code>akhwat</code>), domisili tingkat provinsi dan kabupaten/kota, riwayat pendidikan, riwayat tahfizh/sanad, pengalaman pengabdian, serta keahlian.
          </p>
        </section>

        <section>
          <h3 class="card-title">2. Perlindungan Adab &amp; Privasi Lintas-Gender</h3>
          <p style="margin:0;">
            Sistem menerapkan validasi privasi di tingkat server untuk menjaga adab interaksi antar-alumni:
          </p>
          <ul style="margin:0.4rem 0 0; padding-left:1.25rem;">
            <li>Informasi kontak pribadi (email, nomor telepon, WhatsApp, Telegram) <strong>tidak pernah ditampilkan</strong> kepada pengguna lawan jenis.</li>
            <li>Permintaan koneksi jejaring, rekomendasi keahlian, dan program mentorship hanya diperkenankan antar-alumni sesama jenis.</li>
            <li>Anda dapat mengatur visibilitas kontak pribadi melalui menu <em>Sunting Profil</em> (hanya koneksi sesama gender, semua alumni sesama gender, atau admin saja).</li>
          </ul>
        </section>

        <section>
          <h3 class="card-title">3. Peta Sebaran Wilayah Tingkat Kota</h3>
          <p style="margin:0;">
            Peta sebaran alumni pada OpenStreetMap hanya menampilkan agregasi jumlah alumni di tingkat <strong>Kabupaten/Kota</strong>. Sistem tidak menyimpan maupun memetakan koordinat alamat rumah pribadi Anda.
          </p>
        </section>

        <section>
          <h3 class="card-title">4. Ketentuan Penggunaan Komunitas</h3>
          <ul style="margin:0.4rem 0 0; padding-left:1.25rem;">
            <li>Portal ini dikhususkan untuk silaturahmi, dakwah, pendidikan, karier pengajar/dai, dan informasi resmi Ma'had.</li>
            <li>Dilarang menggunakan portal untuk penggalangan dana/donasi, transaksi keuangan, maupun promosi bisnis/jualan komersial.</li>
            <li>Setiap pengguna wajib menjaga akhlak, adab komunikasi, dan keakuratan informasi yang dibagikan.</li>
          </ul>
        </section>

        <section>
          <h3 class="card-title">5. Hak Pengguna atas Data</h3>
          <p style="margin:0;">
            Anda berhak memperbarui data profil, menghapus riwayat pendidikan/sanad/pengalaman, serta mengubah pengaturan privasi kontak kapan saja melalui akun Anda.
          </p>
        </section>
      </div>
    </div>
  `;

  if (onBack) {
    document.getElementById('privacy-back-btn')?.addEventListener('click', onBack);
  }
}
