import 'package:flutter/material.dart';
import 'package:image_picker/image_picker.dart';
import '../services/api_client.dart';
import '../theme/app_theme.dart';
import '../widgets/alumni_avatar.dart';
import '../widgets/region_picker.dart';

class ProfileScreen extends StatefulWidget {
  final String? alumniId;
  final Map<String, dynamic> currentUser;
  final VoidCallback? onLogout;
  final void Function(Map<String, dynamic> updated)? onProfileUpdated;

  const ProfileScreen({
    super.key,
    this.alumniId,
    required this.currentUser,
    this.onLogout,
    this.onProfileUpdated,
  });

  @override
  State<ProfileScreen> createState() => _ProfileScreenState();
}

class _ProfileScreenState extends State<ProfileScreen> {
  Map<String, dynamic>? _detail;
  bool _loading = true;
  String? _error;

  String get _targetId => widget.alumniId ?? (widget.currentUser['id'] as String);
  bool get _isMe => _targetId == widget.currentUser['id'];

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final res = await ApiClient.get('/alumni/$_targetId');
      if (mounted) {
        setState(() => _detail = Map<String, dynamic>.from(res as Map));
      }
    } catch (e) {
      if (mounted) setState(() => _error = e.toString());
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  Future<void> _showEditProfile() async {
    final p = Map<String, dynamic>.from(_detail!['profile'] as Map);
    final nameCtrl = TextEditingController(text: p['full_name'] ?? '');
    final headCtrl = TextEditingController(text: p['headline'] ?? '');
    final roleCtrl = TextEditingController(text: p['current_role'] ?? '');
    final instCtrl = TextEditingController(text: p['current_institution'] ?? '');
    final waCtrl = TextEditingController(text: p['whatsapp'] ?? '');
    final bioCtrl = TextEditingController(text: p['bio'] ?? '');
    String prov = p['province'] ?? '';
    String city = p['city'] ?? '';
    String country = p['country'] ?? 'Indonesia';
    String vis = p['contact_visibility'] ?? 'same_gender_alumni';
    if (vis == 'connections_same_gender') vis = 'same_gender_alumni';
    XFile? pickedPhoto;

    await showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setModalState) => Padding(
          padding: EdgeInsets.fromLTRB(
            16,
            16,
            16,
            MediaQuery.of(ctx).viewInsets.bottom + 16,
          ),
          child: SingleChildScrollView(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              mainAxisSize: MainAxisSize.min,
              children: [
                const Text(
                  'Sunting Profil',
                  style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold),
                ),
                const SizedBox(height: 12),
                OutlinedButton.icon(
                  onPressed: () async {
                    final img = await ImagePicker().pickImage(source: ImageSource.gallery);
                    if (img != null) setModalState(() => pickedPhoto = img);
                  },
                  icon: const Icon(Icons.photo_camera),
                  label: Text(
                    pickedPhoto == null
                        ? 'Pilih Foto Profil (Maks 1920px JPEG)'
                        : 'Foto: ${pickedPhoto!.name}',
                  ),
                ),
                const SizedBox(height: 10),
                TextField(controller: nameCtrl, decoration: const InputDecoration(labelText: 'Nama Lengkap')),
                const SizedBox(height: 8),
                TextField(controller: headCtrl, decoration: const InputDecoration(labelText: 'Headline')),
                const SizedBox(height: 8),
                TextField(controller: roleCtrl, decoration: const InputDecoration(labelText: 'Peran Saat Ini')),
                const SizedBox(height: 8),
                TextField(controller: instCtrl, decoration: const InputDecoration(labelText: 'Lembaga / Tempat Kerja')),
                const SizedBox(height: 8),
                RegionPicker(
                  initialProvince: prov,
                  initialCity: city,
                  initialCountry: country,
                  onChanged: (pr, ci, co) {
                    prov = pr;
                    city = ci;
                    country = co;
                  },
                ),
                const SizedBox(height: 8),
                TextField(controller: waCtrl, decoration: const InputDecoration(labelText: 'WhatsApp')),
                const SizedBox(height: 8),
                DropdownButtonFormField<String>(
                  initialValue: vis,
                  decoration: const InputDecoration(labelText: 'Privasi Kontak'),
                  items: const [
                    DropdownMenuItem(
                      value: 'same_gender_alumni',
                      child: Text('Semua Alumni Sesama Gender'),
                    ),
                    DropdownMenuItem(value: 'admin_only', child: Text('Admin Saja')),
                  ],
                  onChanged: (v) => vis = v ?? 'same_gender_alumni',
                ),
                const SizedBox(height: 8),
                TextField(
                  controller: bioCtrl,
                  maxLines: 3,
                  decoration: const InputDecoration(labelText: 'Bio'),
                ),
                const SizedBox(height: 12),
                ElevatedButton(
                  onPressed: () async {
                    try {
                      String? avatarUrl;
                      if (pickedPhoto != null) {
                        final up = await ApiClient.uploadImage(pickedPhoto!);
                        avatarUrl = up['url'] as String?;
                      }
                      final updated = await ApiClient.put('/profile', {
                        'full_name': nameCtrl.text.trim(),
                        'headline': headCtrl.text.trim(),
                        'current_role': roleCtrl.text.trim(),
                        'current_institution': instCtrl.text.trim(),
                        'province': prov,
                        'city': city,
                        'country': country.isEmpty ? 'Luar Negeri' : country,
                        'whatsapp': waCtrl.text.trim(),
                        'contact_visibility': vis,
                        'bio': bioCtrl.text.trim(),
                        'avatar_url': ?avatarUrl,
                      });
                      widget.onProfileUpdated?.call(Map<String, dynamic>.from(updated as Map));
                      if (ctx.mounted) Navigator.pop(ctx);
                      _load();
                    } catch (e) {
                      if (mounted) {
                        ScaffoldMessenger.of(context).showSnackBar(
                          SnackBar(content: Text(e.toString())),
                        );
                      }
                    }
                  },
                  child: const Text('Simpan Perubahan'),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Future<void> _showSimpleAddDialog({
    required String title,
    required List<MapEntry<String, TextEditingController>> fields,
    required String endpoint,
    Map<String, dynamic> Function()? extraBuilder,
  }) async {
    await showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(title),
        content: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: fields
                .map(
                  (f) => Padding(
                    padding: const EdgeInsets.only(bottom: 8),
                    child: TextField(
                      controller: f.value,
                      decoration: InputDecoration(labelText: f.key),
                    ),
                  ),
                )
                .toList(),
          ),
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx), child: const Text('Batal')),
          ElevatedButton(
            onPressed: () async {
              try {
                final body = extraBuilder != null ? extraBuilder() : <String, dynamic>{};
                await ApiClient.post(endpoint, body);
                if (ctx.mounted) Navigator.pop(ctx);
                _load();
              } catch (e) {
                if (mounted) {
                  ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
                }
              }
            },
            child: const Text('Simpan'),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final body = _loading
        ? const Center(child: CircularProgressIndicator())
        : _error != null
            ? Center(child: Text(_error!))
            : _buildContent();

    if (widget.alumniId != null) {
      return Scaffold(
        appBar: AppBar(title: const Text('Profil Alumni')),
        body: body,
      );
    }
    return body;
  }

  Widget _buildContent() {
    final p = Map<String, dynamic>.from(_detail!['profile'] as Map);
    final tahfizh = (_detail!['tahfizh_sanad'] as List?) ?? [];
    final experiences = (_detail!['experiences'] as List?) ?? [];
    final educations = (_detail!['educations'] as List?) ?? [];
    final skills = (_detail!['skills'] as List?) ?? [];
    final sameGender = widget.currentUser['gender'] == p['gender'];

    return RefreshIndicator(
      onRefresh: _load,
      child: ListView(
        padding: const EdgeInsets.all(12),
        children: [
          Card(
            clipBehavior: Clip.antiAlias,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Container(
                  height: 82,
                  decoration: const BoxDecoration(
                    gradient: LinearGradient(
                      colors: [AppTheme.primary, AppTheme.primaryDark],
                    ),
                    border: Border(bottom: BorderSide(color: AppTheme.gold, width: 2.5)),
                  ),
                ),
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Transform.translate(
                        offset: const Offset(0, -30),
                        child: Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          crossAxisAlignment: CrossAxisAlignment.end,
                          children: [
                            Container(
                              decoration: BoxDecoration(
                                shape: BoxShape.circle,
                                border: Border.all(color: Colors.white, width: 3),
                              ),
                              child: AlumniAvatar(
                                name: p['full_name'] ?? '',
                                gender: p['gender'] ?? 'ikhwan',
                                avatarUrl: p['avatar_url'] ?? '',
                                radius: 34,
                              ),
                            ),
                            if (_isMe)
                              Row(
                                children: [
                                  ElevatedButton.icon(
                                    onPressed: _showEditProfile,
                                    icon: const Icon(Icons.edit, size: 16),
                                    label: const Text('Sunting'),
                                  ),
                                  if (widget.onLogout != null) ...[
                                    const SizedBox(width: 8),
                                    OutlinedButton(
                                      onPressed: widget.onLogout,
                                      child: const Text('Keluar'),
                                    ),
                                  ],
                                ],
                              ),
                          ],
                        ),
                      ),
                      Text(
                        p['full_name'] ?? '',
                        style: const TextStyle(fontSize: 20, fontWeight: FontWeight.bold),
                      ),
                      const SizedBox(height: 4),
                      Wrap(
                        spacing: 6,
                        runSpacing: 4,
                        children: [
                          GenderBadge(gender: p['gender'] ?? 'ikhwan'),
                          Chip(
                            label: Text('Angkatan ${p['graduation_year']}'),
                            visualDensity: VisualDensity.compact,
                          ),
                        ],
                      ),
                      if ((p['headline'] ?? '').toString().isNotEmpty) ...[
                        const SizedBox(height: 6),
                        Text(p['headline'], style: const TextStyle(color: AppTheme.textMuted)),
                      ],
                      const SizedBox(height: 4),
                      Text(
                        [p['current_institution'], p['city'], p['province'], p['country']]
                            .where((e) => e != null && e.toString().isNotEmpty)
                            .join(' · '),
                        style: const TextStyle(color: AppTheme.textMuted, fontSize: 13),
                      ),
                      if ((p['bio'] ?? '').toString().isNotEmpty) ...[
                        const SizedBox(height: 8),
                        Text(p['bio']),
                      ],
                      const SizedBox(height: 10),
                      Container(
                        width: double.infinity,
                        padding: const EdgeInsets.all(10),
                        decoration: BoxDecoration(
                          color: const Color(0xFFFFFBEB),
                          border: Border.all(color: const Color(0xFFFDE68A)),
                          borderRadius: BorderRadius.circular(8),
                        ),
                        child: Text(
                          p['can_view_contact'] == true
                              ? 'Kontak: Email ${p['email'] ?? '-'} · WA ${p['whatsapp'] ?? '-'}'
                              : 'Kontak pribadi disembunyikan sesuai pengaturan privasi & adab.',
                          style: const TextStyle(fontSize: 12.5, color: Color(0xFF78350F)),
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 10),
          _sectionCard(
            title: 'Riwayat Hafalan & Sanad',
            onAdd: _isMe ? _addTahfizh : null,
            children: tahfizh.isEmpty
                ? [const Text('Belum ada catatan hafalan/sanad.', style: TextStyle(color: AppTheme.textMuted))]
                : tahfizh
                    .map<Widget>((t) => ListTile(
                          dense: true,
                          contentPadding: EdgeInsets.zero,
                          title: Text(t['title'] ?? '', style: const TextStyle(fontWeight: FontWeight.w600)),
                          subtitle: Text('${t['category']} ${t['teacher_name'] ?? ''}'),
                        ))
                    .toList(),
          ),
          _sectionCard(
            title: 'Pengabdian & Profesi',
            onAdd: _isMe ? _addExperience : null,
            children: experiences.isEmpty
                ? [const Text('Belum ada riwayat pengabdian.', style: TextStyle(color: AppTheme.textMuted))]
                : experiences
                    .map<Widget>((e) => ListTile(
                          dense: true,
                          contentPadding: EdgeInsets.zero,
                          title: Text('${e['role_title']} — ${e['organization_name']}'),
                          subtitle: Text('${e['start_year']} · ${e['city'] ?? ''}'),
                        ))
                    .toList(),
          ),
          _sectionCard(
            title: 'Pendidikan Lanjut',
            onAdd: _isMe ? _addEducation : null,
            children: educations.isEmpty
                ? [const Text('Belum ada riwayat pendidikan.', style: TextStyle(color: AppTheme.textMuted))]
                : educations
                    .map<Widget>((e) => ListTile(
                          dense: true,
                          contentPadding: EdgeInsets.zero,
                          title: Text('${e['degree']} ${e['field_of_study']}'),
                          subtitle: Text('${e['institution_name']} (${e['start_year']})'),
                        ))
                    .toList(),
          ),
          _sectionCard(
            title: 'Keahlian & Rekomendasi',
            onAdd: _isMe ? _addSkill : null,
            children: skills.isEmpty
                ? [const Text('Belum ada keahlian tercatat.', style: TextStyle(color: AppTheme.textMuted))]
                : [
                    Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      children: skills.map<Widget>((s) {
                        return ActionChip(
                          label: Text('${s['skill_name']} (${s['endorsements_count']})'),
                          onPressed: (!_isMe && sameGender)
                              ? () async {
                                  try {
                                    await ApiClient.post('/network/skills/${s['user_skill_id']}/endorse', {});
                                    _load();
                                  } catch (e) {
                                    if (mounted) {
                                      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
                                    }
                                  }
                                }
                              : null,
                        );
                      }).toList(),
                    ),
                  ],
          ),
        ],
      ),
    );
  }

  void _addTahfizh() {
    final titleCtrl = TextEditingController();
    final teacherCtrl = TextEditingController();
    _showSimpleAddDialog(
      title: 'Tambah Hafalan / Sanad',
      endpoint: '/profile/tahfizh-sanad',
      fields: [
        MapEntry('Judul (misal: 30 Juz Mutqin)', titleCtrl),
        MapEntry('Guru / Syaikh', teacherCtrl),
      ],
      extraBuilder: () => {
        'category': 'tahfizh_quran',
        'title': titleCtrl.text.trim(),
        'teacher_name': teacherCtrl.text.trim(),
      },
    );
  }

  void _addExperience() {
    final roleCtrl = TextEditingController();
    final orgCtrl = TextEditingController();
    final cityCtrl = TextEditingController();
    _showSimpleAddDialog(
      title: 'Tambah Pengabdian / Profesi',
      endpoint: '/profile/experiences',
      fields: [
        MapEntry('Jabatan / Peran', roleCtrl),
        MapEntry('Lembaga / Instansi', orgCtrl),
        MapEntry('Kota', cityCtrl),
      ],
      extraBuilder: () => {
        'role_title': roleCtrl.text.trim(),
        'organization_name': orgCtrl.text.trim(),
        'category': 'mengajar',
        'city': cityCtrl.text.trim(),
        'start_year': DateTime.now().year,
        'is_current': true,
      },
    );
  }

  void _addEducation() {
    final instCtrl = TextEditingController();
    final degCtrl = TextEditingController();
    final fieldCtrl = TextEditingController();
    _showSimpleAddDialog(
      title: 'Tambah Pendidikan Lanjut',
      endpoint: '/profile/educations',
      fields: [
        MapEntry('Universitas / Ma\'had Aly', instCtrl),
        MapEntry('Jenjang (S1/S2/Lc)', degCtrl),
        MapEntry('Bidang Studi', fieldCtrl),
      ],
      extraBuilder: () => {
        'institution_name': instCtrl.text.trim(),
        'degree': degCtrl.text.trim(),
        'field_of_study': fieldCtrl.text.trim(),
        'start_year': DateTime.now().year,
      },
    );
  }

  void _addSkill() {
    final skillCtrl = TextEditingController();
    _showSimpleAddDialog(
      title: 'Tambah Keahlian',
      endpoint: '/profile/skills',
      fields: [MapEntry('Nama Keahlian', skillCtrl)],
      extraBuilder: () => {
        'skill_name': skillCtrl.text.trim(),
        'proficiency': 'menengah',
      },
    );
  }

  Widget _sectionCard({
    required String title,
    VoidCallback? onAdd,
    required List<Widget> children,
  }) {
    return Card(
      margin: const EdgeInsets.only(bottom: 10),
      child: Padding(
        padding: const EdgeInsets.all(14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(title, style: const TextStyle(fontSize: 15, fontWeight: FontWeight.bold)),
                if (onAdd != null)
                  TextButton.icon(
                    onPressed: onAdd,
                    icon: const Icon(Icons.add, size: 16),
                    label: const Text('Tambah'),
                  ),
              ],
            ),
            const Divider(height: 12),
            ...children,
          ],
        ),
      ),
    );
  }
}
