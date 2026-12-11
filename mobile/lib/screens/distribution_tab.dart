import 'package:flutter/material.dart';
import 'package:flutter_map/flutter_map.dart';
import 'package:latlong2/latlong.dart';
import '../services/api_client.dart';
import '../services/region_service.dart';
import '../theme/app_theme.dart';
import '../widgets/alumni_avatar.dart';
import 'profile_screen.dart';

class DistributionTab extends StatefulWidget {
  final Map<String, dynamic> currentUser;
  const DistributionTab({super.key, required this.currentUser});

  @override
  State<DistributionTab> createState() => _DistributionTabState();
}

class _DistributionTabState extends State<DistributionTab> {
  bool _loading = true;
  String _selectedCity = '';
  String _selectedWorkplace = '';
  String _selectedEducation = '';

  List<dynamic> _items = [];
  List<dynamic> _cities = [];
  List<dynamic> _workplaces = [];
  List<dynamic> _educations = [];
  final Map<String, LatLng> _markerCoords = {};

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() => _loading = true);
    try {
      final params = <String, String>{};
      if (_selectedCity.isNotEmpty) params['city'] = _selectedCity;
      if (_selectedWorkplace.isNotEmpty) params['institution'] = _selectedWorkplace;
      if (_selectedEducation.isNotEmpty) params['education'] = _selectedEducation;
      final qs = params.isEmpty
          ? ''
          : '?${params.entries.map((e) => '${e.key}=${Uri.encodeComponent(e.value)}').join('&')}';

      final res = Map<String, dynamic>.from(await ApiClient.get('/directory/alumni$qs') as Map);
      final dist = (res['distribution'] as List?) ?? [];

      for (final d in dist) {
        final city = (d['city'] ?? '').toString();
        final country = (d['country'] ?? 'Indonesia').toString();
        if (city.isNotEmpty && !_markerCoords.containsKey(city)) {
          final ll = await RegionService.resolveCityCoords(city, country);
          if (ll != null) _markerCoords[city] = ll;
        }
      }

      if (mounted) {
        setState(() {
          _items = (res['items'] as List?) ?? [];
          _cities = dist;
          _workplaces = (res['workplace_distribution'] as List?) ?? [];
          _educations = (res['education_distribution'] as List?) ?? [];
        });
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
      }
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final hasFilter = _selectedCity.isNotEmpty ||
        _selectedWorkplace.isNotEmpty ||
        _selectedEducation.isNotEmpty;

    final markers = _cities
        .where((c) => _markerCoords.containsKey(c['city']))
        .map((c) {
          final city = c['city'] as String;
          final count = c['alumni_count'] as int;
          final selected = _selectedCity == city;
          return Marker(
            point: _markerCoords[city]!,
            width: 38,
            height: 38,
            child: GestureDetector(
              onTap: () {
                setState(() => _selectedCity = selected ? '' : city);
                _load();
              },
              child: Container(
                decoration: BoxDecoration(
                  color: selected ? AppTheme.gold : AppTheme.primary,
                  shape: BoxShape.circle,
                  border: Border.all(color: Colors.white, width: 2),
                ),
                alignment: Alignment.center,
                child: Text(
                  '$count',
                  style: const TextStyle(
                    color: Colors.white,
                    fontWeight: FontWeight.bold,
                    fontSize: 12,
                  ),
                ),
              ),
            ),
          );
        })
        .toList();

    return RefreshIndicator(
      onRefresh: _load,
      child: ListView(
        padding: const EdgeInsets.all(12),
        children: [
          Card(
            child: Padding(
              padding: const EdgeInsets.all(12),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      const Text(
                        'Peta Sebaran Kota',
                        style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold),
                      ),
                      if (hasFilter)
                        TextButton(
                          onPressed: () {
                            setState(() {
                              _selectedCity = '';
                              _selectedWorkplace = '';
                              _selectedEducation = '';
                            });
                            _load();
                          },
                          child: const Text('Reset Filter'),
                        ),
                    ],
                  ),
                  const SizedBox(height: 8),
                  SizedBox(
                    height: 240,
                    child: ClipRRect(
                      borderRadius: BorderRadius.circular(10),
                      child: FlutterMap(
                        options: const MapOptions(
                          initialCenter: LatLng(-2.5, 112.0),
                          initialZoom: 4.5,
                        ),
                        children: [
                          TileLayer(
                            urlTemplate: 'https://tile.openstreetmap.org/{z}/{x}/{y}.png',
                            userAgentPackageName: 'id.sch.mahadalyusro.alumni_al_yusro',
                          ),
                          MarkerLayer(markers: markers),
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(height: 10),
                  Wrap(
                    spacing: 6,
                    runSpacing: 6,
                    children: _cities.map((c) {
                      final city = c['city'].toString();
                      return FilterChip(
                        label: Text('$city (${c['alumni_count']})'),
                        selected: _selectedCity == city,
                        onSelected: (_) {
                          setState(() => _selectedCity = _selectedCity == city ? '' : city);
                          _load();
                        },
                      );
                    }).toList(),
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 10),
          _chipSection(
            title: 'Sebaran Lembaga Kerja / Pengabdian',
            items: _workplaces,
            selected: _selectedWorkplace,
            onSelect: (val) {
              setState(() => _selectedWorkplace = _selectedWorkplace == val ? '' : val);
              _load();
            },
          ),
          const SizedBox(height: 10),
          _chipSection(
            title: 'Sebaran Tempat Kuliah / Studi Lanjut',
            items: _educations,
            selected: _selectedEducation,
            onSelect: (val) {
              setState(() => _selectedEducation = _selectedEducation == val ? '' : val);
              _load();
            },
          ),
          const SizedBox(height: 10),
          if (_loading)
            const Center(child: Padding(padding: EdgeInsets.all(20), child: CircularProgressIndicator()))
          else
            Card(
              child: Padding(
                padding: const EdgeInsets.all(12),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'Daftar Alumni (${_items.length})',
                      style: const TextStyle(fontSize: 15, fontWeight: FontWeight.bold),
                    ),
                    const Divider(),
                    ..._items.map((u) => ListTile(
                          contentPadding: EdgeInsets.zero,
                          leading: AlumniAvatar(
                            name: u['full_name'] ?? '',
                            gender: u['gender'] ?? 'ikhwan',
                            avatarUrl: u['avatar_url'] ?? '',
                          ),
                          title: Text(u['full_name'] ?? '', style: const TextStyle(fontWeight: FontWeight.w600)),
                          subtitle: Text(
                            'Angkatan ${u['graduation_year']} · ${[u['current_institution'], u['city']].where((e) => e != null && e.toString().isNotEmpty).join(' · ')}',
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
                        )),
                  ],
                ),
              ),
            ),
        ],
      ),
    );
  }

  Widget _chipSection({
    required String title,
    required List<dynamic> items,
    required String selected,
    required void Function(String) onSelect,
  }) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(title, style: const TextStyle(fontSize: 14.5, fontWeight: FontWeight.bold)),
            const SizedBox(height: 8),
            if (items.isEmpty)
              const Text('Belum ada data.', style: TextStyle(color: AppTheme.textMuted))
            else
              Wrap(
                spacing: 6,
                runSpacing: 6,
                children: items.map((e) {
                  final name = e['name'].toString();
                  return FilterChip(
                    label: Text('$name (${e['alumni_count']})'),
                    selected: selected == name,
                    onSelected: (_) => onSelect(name),
                  );
                }).toList(),
              ),
          ],
        ),
      ),
    );
  }
}
