import 'package:flutter/material.dart';
import '../services/api_client.dart';
import '../theme/app_theme.dart';
import '../widgets/alumni_avatar.dart';
import '../widgets/region_picker.dart';
import 'profile_screen.dart';

class DirectoryTab extends StatefulWidget {
  final Map<String, dynamic> currentUser;
  const DirectoryTab({super.key, required this.currentUser});

  @override
  State<DirectoryTab> createState() => _DirectoryTabState();
}

class _DirectoryTabState extends State<DirectoryTab> {
  bool _showInstitutions = false;
  bool _loading = true;
  List<dynamic> _alumni = [];
  List<dynamic> _institutions = [];
  final _searchCtrl = TextEditingController();

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    setState(() => _loading = true);
    try {
      final q = _searchCtrl.text.trim();
      if (_showInstitutions) {
        final qs = q.isNotEmpty ? '?q=${Uri.encodeComponent(q)}' : '';
        final list = await ApiClient.get('/institutions$qs');
        if (mounted) setState(() => _institutions = list as List);
      } else {
        final qs = q.isNotEmpty ? '?q=${Uri.encodeComponent(q)}' : '';
        final res = await ApiClient.get('/directory/alumni$qs');
        if (mounted) setState(() => _alumni = (res['items'] as List?) ?? []);
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
      }
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  Future<void> _showCreateInstitution() async {
    final nameCtrl = TextEditingController();
    final descCtrl = TextEditingController();
    String cat = 'pondok_pesantren';
    String prov = '';
    String city = '';
    String country = 'Indonesia';

    await showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      builder: (ctx) => Padding(
        padding: EdgeInsets.fromLTRB(16, 16, 16, MediaQuery.of(ctx).viewInsets.bottom + 16),
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const Text('Daftarkan Lembaga', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
              const SizedBox(height: 10),
              TextField(controller: nameCtrl, decoration: const InputDecoration(labelText: 'Nama Lembaga')),
              const SizedBox(height: 8),
              DropdownButtonFormField<String>(
                initialValue: cat,
                decoration: const InputDecoration(labelText: 'Kategori'),
                items: const [
                  DropdownMenuItem(value: 'pondok_pesantren', child: Text('Pondok Pesantren')),
                  DropdownMenuItem(value: 'mahad_tahfizh', child: Text('Ma\'had Tahfizh')),
                  DropdownMenuItem(value: 'sekolah_islam', child: Text('Sekolah Islam')),
                  DropdownMenuItem(value: 'majelis_taklim', child: Text('Majelis Taklim')),
                  DropdownMenuItem(value: 'lembaga_dakwah', child: Text('Lembaga Dakwah')),
                  DropdownMenuItem(value: 'yayasan_pendidikan', child: Text('Yayasan Pendidikan')),
                ],
                onChanged: (v) => cat = v ?? 'pondok_pesantren',
              ),
              const SizedBox(height: 8),
              RegionPicker(
                onChanged: (pr, ci, co) {
                  prov = pr;
                  city = ci;
                  country = co;
                },
              ),
              const SizedBox(height: 8),
              TextField(
                controller: descCtrl,
                maxLines: 3,
                decoration: const InputDecoration(labelText: 'Deskripsi'),
              ),
              const SizedBox(height: 12),
              ElevatedButton(
                onPressed: () async {
                  if (nameCtrl.text.trim().isEmpty || city.isEmpty) return;
                  await ApiClient.post('/institutions', {
                    'name': nameCtrl.text.trim(),
                    'category': cat,
                    'province': prov,
                    'city': city,
                    'country': country.isEmpty ? 'Luar Negeri' : country,
                    'description': descCtrl.text.trim(),
                    'my_role': 'pengajar',
                  });
                  if (ctx.mounted) Navigator.pop(ctx);
                  _load();
                },
                child: const Text('Simpan Lembaga'),
              ),
            ],
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(12, 10, 12, 6),
          child: Column(
            children: [
              Row(
                children: [
                  Expanded(
                    child: SegmentedButton<bool>(
                      segments: const [
                        ButtonSegment(value: false, label: Text('Alumni')),
                        ButtonSegment(value: true, label: Text('Lembaga')),
                      ],
                      selected: {_showInstitutions},
                      onSelectionChanged: (s) {
                        setState(() => _showInstitutions = s.first);
                        _load();
                      },
                    ),
                  ),
                  if (_showInstitutions) ...[
                    const SizedBox(width: 8),
                    IconButton.filled(
                      onPressed: _showCreateInstitution,
                      icon: const Icon(Icons.add),
                      tooltip: 'Daftarkan Lembaga',
                    ),
                  ],
                ],
              ),
              const SizedBox(height: 8),
              TextField(
                controller: _searchCtrl,
                onSubmitted: (_) => _load(),
                decoration: InputDecoration(
                  hintText: _showInstitutions ? 'Cari lembaga...' : 'Cari nama atau peran alumni...',
                  suffixIcon: IconButton(
                    icon: const Icon(Icons.search),
                    onPressed: _load,
                  ),
                ),
              ),
            ],
          ),
        ),
        Expanded(
          child: _loading
              ? const Center(child: CircularProgressIndicator())
              : RefreshIndicator(
                  onRefresh: _load,
                  child: ListView.builder(
                    padding: const EdgeInsets.all(12),
                    itemCount: _showInstitutions ? _institutions.length : _alumni.length,
                    itemBuilder: (_, i) {
                      if (_showInstitutions) {
                        final inst = _institutions[i];
                        return Card(
                          margin: const EdgeInsets.only(bottom: 10),
                          child: ListTile(
                            title: Text(inst['name'] ?? '', style: const TextStyle(fontWeight: FontWeight.bold)),
                            subtitle: Text(
                              '${inst['city']}, ${inst['country']} · ${inst['alumni_count']} Alumni\n${inst['description'] ?? ''}',
                            ),
                            isThreeLine: true,
                            trailing: TextButton(
                              onPressed: () async {
                                await ApiClient.post('/institutions/${inst['id']}/join', {});
                                _load();
                              },
                              child: const Text('Gabung'),
                            ),
                          ),
                        );
                      }
                      final u = _alumni[i];
                      return Card(
                        margin: const EdgeInsets.only(bottom: 8),
                        child: ListTile(
                          leading: AlumniAvatar(
                            name: u['full_name'] ?? '',
                            gender: u['gender'] ?? 'ikhwan',
                            avatarUrl: u['avatar_url'] ?? '',
                          ),
                          title: Row(
                            children: [
                              Flexible(
                                child: Text(
                                  u['full_name'] ?? '',
                                  style: const TextStyle(fontWeight: FontWeight.bold),
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                              const SizedBox(width: 6),
                              GenderBadge(gender: u['gender'] ?? 'ikhwan'),
                            ],
                          ),
                          subtitle: Text(
                            'Angkatan ${u['graduation_year']} · ${[u['current_institution'], u['city']].where((e) => e != null && e.toString().isNotEmpty).join(' · ')}',
                            style: const TextStyle(color: AppTheme.textMuted),
                          ),
                          onTap: () => Navigator.push(
                            context,
                            MaterialPageRoute(
                              builder: (_) => ProfileScreen(
                                alumniId: u['id'],
                                currentUser: widget.currentUser,
                              ),
                            ),
                          ),
                        ),
                      );
                    },
                  ),
                ),
        ),
      ],
    );
  }
}
