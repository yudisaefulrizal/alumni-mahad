import 'package:flutter/material.dart';
import '../theme/app_theme.dart';

class PrivacyPolicyScreen extends StatelessWidget {
  const PrivacyPolicyScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Kebijakan Privasi & Ketentuan')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: const Color(0xFFFFFBEB),
              border: Border.all(color: const Color(0xFFFDE68A)),
              borderRadius: BorderRadius.circular(10),
            ),
            child: const Text(
              'Dokumen ini menjelaskan pengelolaan data alumni, perlindungan adab lintas-gender, serta etika komunitas Ma\'had Tahfizh Al Yusro.',
              style: TextStyle(color: Color(0xFF78350F), fontSize: 13),
            ),
          ),
          const SizedBox(height: 16),
          _section(
            '1. Data yang Dikumpulkan',
            'Portal mengumpulkan data sukarela untuk silaturahmi keilmuan dan jejaring alumni: nama lengkap, angkatan, gender (ikhwan/akhwat), domisili tingkat provinsi & kabupaten/kota, riwayat pendidikan, tahfizh/sanad, pengabdian, dan keahlian.',
          ),
          _section(
            '2. Perlindungan Adab & Privasi Lintas-Gender',
            '• Informasi kontak pribadi (email, telepon, WhatsApp, Telegram) tidak pernah ditampilkan ke lawan jenis.\n'
            '• Kiriman linimasa dan rekomendasi keahlian dipisahkan ketat sesama gender.\n'
            '• Visibilitas kontak dapat diatur melalui menu Sunting Profil.',
          ),
          _section(
            '3. Peta Sebaran Tingkat Kota',
            'Peta OpenStreetMap hanya menampilkan agregasi alumni di tingkat Kabupaten/Kota, tidak menyimpan atau menampilkan alamat rumah pribadi.',
          ),
          _section(
            '4. Ketentuan Komunitas',
            '• Dilarang menggunakan portal untuk donasi, crowdfunding, transaksi keuangan, atau promosi jualan komersial.\n'
            '• Kiriman yang menerima lebih dari 3 laporan dari alumni akan dihapus otomatis oleh sistem.',
          ),
        ],
      ),
    );
  }

  Widget _section(String title, String body) {
    return Card(
      margin: const EdgeInsets.only(bottom: 12),
      child: Padding(
        padding: const EdgeInsets.all(14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              title,
              style: const TextStyle(
                fontWeight: FontWeight.bold,
                fontSize: 15,
                color: AppTheme.primaryDark,
              ),
            ),
            const SizedBox(height: 6),
            Text(body, style: const TextStyle(height: 1.45)),
          ],
        ),
      ),
    );
  }
}
