import 'package:flutter/material.dart';
import 'package:image_picker/image_picker.dart';
import '../config/api_config.dart';
import '../services/api_client.dart';
import '../theme/app_theme.dart';
import '../widgets/alumni_avatar.dart';
import 'profile_screen.dart';

class FeedTab extends StatefulWidget {
  final Map<String, dynamic> currentUser;
  const FeedTab({super.key, required this.currentUser});

  @override
  State<FeedTab> createState() => _FeedTabState();
}

class _FeedTabState extends State<FeedTab> {
  static const Map<String, String> _categories = {
    '': 'Semua',
    'wawasan': 'Wawasan',
    'catatan_kajian': 'Catatan Kajian',
    'kabar_studi': 'Kabar Studi',
    'kiprah_dakwah': 'Kiprah Dakwah',
    'lowongan': 'Lowongan',
    'agenda': 'Agenda',
    'tanya_jawab': 'Tanya Jawab',
  };

  String _activeCat = '';
  List<dynamic> _posts = [];
  bool _loading = true;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() => _loading = true);
    try {
      final qs = _activeCat.isNotEmpty ? '?category=$_activeCat' : '';
      final list = await ApiClient.get('/feed$qs');
      if (mounted) setState(() => _posts = list as List);
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
      }
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  Future<void> _showCreatePost() async {
    String cat = 'wawasan';
    final titleCtrl = TextEditingController();
    final contentCtrl = TextEditingController();
    XFile? pickedImage;
    bool submitting = false;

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
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                const Text(
                  'Bagikan di Linimasa',
                  style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold),
                ),
                const SizedBox(height: 12),
                DropdownButtonFormField<String>(
                  initialValue: cat,
                  decoration: const InputDecoration(labelText: 'Kategori'),
                  items: _categories.entries
                      .where((e) => e.key.isNotEmpty)
                      .map((e) => DropdownMenuItem(value: e.key, child: Text(e.value)))
                      .toList(),
                  onChanged: (v) => cat = v ?? 'wawasan',
                ),
                const SizedBox(height: 10),
                TextField(
                  controller: titleCtrl,
                  decoration: const InputDecoration(labelText: 'Judul'),
                ),
                const SizedBox(height: 10),
                TextField(
                  controller: contentCtrl,
                  maxLines: 4,
                  decoration: const InputDecoration(labelText: 'Isi Tulisan / Info'),
                ),
                const SizedBox(height: 10),
                OutlinedButton.icon(
                  onPressed: () async {
                    final img = await ImagePicker().pickImage(source: ImageSource.gallery);
                    if (img != null) setModalState(() => pickedImage = img);
                  },
                  icon: const Icon(Icons.image),
                  label: Text(
                    pickedImage == null
                        ? '+ Lampirkan Foto (Auto-scale 1920px JPEG)'
                        : 'Foto: ${pickedImage!.name}',
                  ),
                ),
                const SizedBox(height: 12),
                ElevatedButton(
                  onPressed: submitting
                      ? null
                      : () async {
                          if (titleCtrl.text.trim().isEmpty || contentCtrl.text.trim().isEmpty) {
                            return;
                          }
                          setModalState(() => submitting = true);
                          try {
                            String imageUrl = '';
                            if (pickedImage != null) {
                              final up = await ApiClient.uploadImage(pickedImage!);
                              imageUrl = (up['url'] as String?) ?? '';
                            }
                            await ApiClient.post('/feed', {
                              'category': cat,
                              'title': titleCtrl.text.trim(),
                              'content': contentCtrl.text.trim(),
                              if (imageUrl.isNotEmpty) 'image_url': imageUrl,
                            });
                            if (ctx.mounted) Navigator.pop(ctx);
                            _load();
                          } catch (e) {
                            setModalState(() => submitting = false);
                            if (mounted) {
                              ScaffoldMessenger.of(context).showSnackBar(
                                SnackBar(content: Text(e.toString())),
                              );
                            }
                          }
                        },
                  child: Text(submitting ? 'Mengunggah...' : 'Terbitkan'),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Future<void> _showComments(String postId) async {
    final commentCtrl = TextEditingController();
    List<dynamic> comments = await ApiClient.get('/feed/$postId/comments') as List;
    if (!mounted) return;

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
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              const Text('Komentar', style: TextStyle(fontSize: 17, fontWeight: FontWeight.bold)),
              const SizedBox(height: 10),
              ConstrainedBox(
                constraints: const BoxConstraints(maxHeight: 280),
                child: comments.isEmpty
                    ? const Padding(
                        padding: EdgeInsets.all(16),
                        child: Text('Belum ada komentar.', style: TextStyle(color: AppTheme.textMuted)),
                      )
                    : ListView.builder(
                        shrinkWrap: true,
                        itemCount: comments.length,
                        itemBuilder: (_, i) {
                          final c = comments[i];
                          return ListTile(
                            dense: true,
                            title: Text(c['author_name'] ?? '', style: const TextStyle(fontWeight: FontWeight.w600)),
                            subtitle: Text(c['content'] ?? ''),
                          );
                        },
                      ),
              ),
              const SizedBox(height: 8),
              Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: commentCtrl,
                      decoration: const InputDecoration(hintText: 'Tulis komentar...'),
                    ),
                  ),
                  const SizedBox(width: 8),
                  ElevatedButton(
                    onPressed: () async {
                      if (commentCtrl.text.trim().isEmpty) return;
                      await ApiClient.post('/feed/$postId/comments', {
                        'content': commentCtrl.text.trim(),
                      });
                      commentCtrl.clear();
                      final updated = await ApiClient.get('/feed/$postId/comments') as List;
                      setModalState(() => comments = updated);
                      _load();
                    },
                    child: const Text('Kirim'),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  Future<void> _reportPost(String postId) async {
    final reasonCtrl = TextEditingController();
    await showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Laporkan Kiriman'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const Text(
              'Kiriman dengan lebih dari 3 laporan akan dihapus otomatis.',
              style: TextStyle(fontSize: 13, color: AppTheme.textMuted),
            ),
            const SizedBox(height: 10),
            TextField(
              controller: reasonCtrl,
              decoration: const InputDecoration(labelText: 'Alasan (Opsional)'),
            ),
          ],
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx), child: const Text('Batal')),
          ElevatedButton(
            onPressed: () async {
              try {
                final res = await ApiClient.post('/feed/$postId/report', {
                  'reason': reasonCtrl.text.trim(),
                });
                if (ctx.mounted) Navigator.pop(ctx);
                if (mounted) {
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text((res['message'] ?? 'Dilaporkan').toString())),
                  );
                }
                _load();
              } catch (e) {
                if (ctx.mounted) Navigator.pop(ctx);
                if (mounted) {
                  ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
                }
              }
            },
            child: const Text('Kirim Laporan'),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      floatingActionButton: FloatingActionButton.extended(
        onPressed: _showCreatePost,
        backgroundColor: AppTheme.primary,
        foregroundColor: Colors.white,
        icon: const Icon(Icons.edit),
        label: const Text('Tulis'),
      ),
      body: Column(
        children: [
          SizedBox(
            height: 48,
            child: ListView(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
              children: _categories.entries.map((e) {
                final selected = _activeCat == e.key;
                return Padding(
                  padding: const EdgeInsets.only(right: 6),
                  child: ChoiceChip(
                    label: Text(e.value),
                    selected: selected,
                    onSelected: (_) {
                      setState(() => _activeCat = e.key);
                      _load();
                    },
                  ),
                );
              }).toList(),
            ),
          ),
          Expanded(
            child: _loading
                ? const Center(child: CircularProgressIndicator())
                : RefreshIndicator(
                    onRefresh: _load,
                    child: _posts.isEmpty
                        ? ListView(
                            children: const [
                              Padding(
                                padding: EdgeInsets.all(24),
                                child: Center(child: Text('Belum ada kiriman pada kategori ini.')),
                              ),
                            ],
                          )
                        : ListView.builder(
                            padding: const EdgeInsets.fromLTRB(12, 4, 12, 80),
                            itemCount: _posts.length,
                            itemBuilder: (_, i) {
                              final p = _posts[i];
                              final imgUrl = ApiConfig.resolveMediaUrl(p['image_url'] ?? '');
                              final isMine = p['author_id'] == widget.currentUser['id'];
                              return Card(
                                margin: const EdgeInsets.only(bottom: 10),
                                child: Padding(
                                  padding: const EdgeInsets.all(14),
                                  child: Column(
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: [
                                      InkWell(
                                        onTap: () => Navigator.push(
                                          context,
                                          MaterialPageRoute(
                                            builder: (_) => ProfileScreen(
                                              alumniId: p['author_id'],
                                              currentUser: widget.currentUser,
                                            ),
                                          ),
                                        ),
                                        child: Row(
                                          children: [
                                            AlumniAvatar(
                                              name: p['author_name'] ?? '',
                                              gender: p['author_gender'] ?? 'ikhwan',
                                              avatarUrl: p['author_avatar_url'] ?? '',
                                            ),
                                            const SizedBox(width: 10),
                                            Expanded(
                                              child: Column(
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: [
                                                  Text(
                                                    p['author_name'] ?? '',
                                                    style: const TextStyle(fontWeight: FontWeight.bold),
                                                  ),
                                                  Text(
                                                    'Angkatan ${p['author_graduation_year']} · ${_categories[p['category']] ?? p['category']}',
                                                    style: const TextStyle(
                                                      fontSize: 12,
                                                      color: AppTheme.textMuted,
                                                    ),
                                                  ),
                                                ],
                                              ),
                                            ),
                                          ],
                                        ),
                                      ),
                                      const SizedBox(height: 10),
                                      Text(
                                        p['title'] ?? '',
                                        style: const TextStyle(fontSize: 15.5, fontWeight: FontWeight.bold),
                                      ),
                                      const SizedBox(height: 4),
                                      Text(p['content'] ?? ''),
                                      if (imgUrl.isNotEmpty) ...[
                                        const SizedBox(height: 8),
                                        ClipRRect(
                                          borderRadius: BorderRadius.circular(8),
                                          child: Image.network(imgUrl, fit: BoxFit.cover),
                                        ),
                                      ],
                                      const Divider(height: 18),
                                      Row(
                                        children: [
                                          TextButton.icon(
                                            onPressed: () async {
                                              await ApiClient.post('/feed/${p['id']}/like', {});
                                              _load();
                                            },
                                            icon: Icon(
                                              p['liked_by_me'] == 1 ? Icons.star : Icons.star_border,
                                              size: 18,
                                            ),
                                            label: Text('Apresiasi (${p['likes_count']})'),
                                          ),
                                          TextButton.icon(
                                            onPressed: () => _showComments(p['id']),
                                            icon: const Icon(Icons.comment_outlined, size: 18),
                                            label: Text('(${p['comments_count']})'),
                                          ),
                                          const Spacer(),
                                          if (!isMine)
                                            TextButton(
                                              onPressed: p['reported_by_me'] == 1
                                                  ? null
                                                  : () => _reportPost(p['id']),
                                              child: Text(
                                                p['reported_by_me'] == 1 ? 'Dilaporkan' : 'Laporkan',
                                                style: const TextStyle(fontSize: 12),
                                              ),
                                            ),
                                        ],
                                      ),
                                    ],
                                  ),
                                ),
                              );
                            },
                          ),
                  ),
          ),
        ],
      ),
    );
  }
}
