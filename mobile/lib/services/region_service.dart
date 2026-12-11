import 'dart:convert';
import 'package:flutter/services.dart';
import 'package:http/http.dart' as http;
import 'package:latlong2/latlong.dart';

class RegionProvince {
  final String code;
  final String name;
  RegionProvince(this.code, this.name);
}

class RegionCity {
  final String code;
  final String provinceCode;
  final String province;
  final String name;
  RegionCity(this.code, this.provinceCode, this.province, this.name);
}

class RegionService {
  static List<RegionProvince>? _provinces;
  static List<RegionCity>? _cities;
  static final Map<String, LatLng> _geoCache = {};

  static const Map<String, LatLng> _knownCities = {
    'bogor': LatLng(-6.5971, 106.806),
    'jakarta': LatLng(-6.2088, 106.8456),
    'jakarta pusat': LatLng(-6.1862, 106.8341),
    'jakarta selatan': LatLng(-6.2615, 106.8106),
    'jakarta timur': LatLng(-6.225, 106.9004),
    'jakarta barat': LatLng(-6.1674, 106.7637),
    'jakarta utara': LatLng(-6.1384, 106.864),
    'depok': LatLng(-6.4025, 106.7942),
    'bekasi': LatLng(-6.2383, 106.9756),
    'tangerang': LatLng(-6.1702, 106.6403),
    'tangerang selatan': LatLng(-6.2886, 106.7179),
    'bandung': LatLng(-6.9175, 107.6191),
    'cirebon': LatLng(-6.732, 108.5523),
    'semarang': LatLng(-6.9667, 110.4167),
    'yogyakarta': LatLng(-7.7956, 110.3695),
    'solo': LatLng(-7.5755, 110.8243),
    'surakarta': LatLng(-7.5755, 110.8243),
    'surabaya': LatLng(-7.2575, 112.7521),
    'malang': LatLng(-7.9666, 112.6326),
    'medan': LatLng(3.5952, 98.6722),
    'palembang': LatLng(-2.9761, 104.7754),
    'makassar': LatLng(-5.1477, 119.4327),
    'banda aceh': LatLng(5.5483, 95.3238),
    'padang': LatLng(-0.9471, 100.4172),
    'pekanbaru': LatLng(0.5071, 101.4478),
    'balikpapan': LatLng(-1.2379, 116.8529),
    'banjarmasin': LatLng(-3.3186, 114.5944),
    'madinah': LatLng(24.5247, 39.5692),
    'makkah': LatLng(21.3891, 39.8579),
    'riyadh': LatLng(24.7136, 46.6753),
    'jeddah': LatLng(21.4858, 39.1925),
    'kairo': LatLng(30.0444, 31.2357),
    'cairo': LatLng(30.0444, 31.2357),
    'kuala lumpur': LatLng(3.139, 101.6869),
  };

  static Future<void> ensureLoaded() async {
    if (_provinces != null && _cities != null) return;
    final raw = await rootBundle.loadString('assets/wilayah-kota.json');
    final data = jsonDecode(raw) as Map<String, dynamic>;
    _provinces = (data['provinces'] as List)
        .map((e) => RegionProvince(e['code'] as String, e['name'] as String))
        .toList()
      ..sort((a, b) => a.name.compareTo(b.name));
    _cities = (data['cities'] as List)
        .map((e) => RegionCity(
              e['code'] as String,
              e['province_code'] as String,
              e['province'] as String,
              e['name'] as String,
            ))
        .toList()
      ..sort((a, b) => a.name.compareTo(b.name));
  }

  static List<RegionProvince> get provinces => _provinces ?? [];

  static List<RegionCity> citiesForProvince(String provinceCode) =>
      (_cities ?? []).where((c) => c.provinceCode == provinceCode).toList();

  static Future<LatLng?> resolveCityCoords(String city, String country) async {
    final lower = city.trim().toLowerCase();
    final stripped =
        lower.replaceFirst(RegExp(r'^(kabupaten|kota|kab\.)\s+'), '').trim();
    if (_knownCities.containsKey(lower)) return _knownCities[lower];
    if (_knownCities.containsKey(stripped)) return _knownCities[stripped];
    if (_geoCache.containsKey(lower)) return _geoCache[lower];

    try {
      final q = Uri.encodeComponent([city, country].where((s) => s.isNotEmpty).join(', '));
      final res = await http.get(
        Uri.parse('https://nominatim.openstreetmap.org/search?q=$q&format=json&limit=1'),
        headers: {'User-Agent': 'AlumniAlYusroMobile/1.0'},
      );
      if (res.statusCode == 200) {
        final list = jsonDecode(res.body) as List;
        if (list.isNotEmpty) {
          final lat = double.parse(list[0]['lat'].toString());
          final lon = double.parse(list[0]['lon'].toString());
          final ll = LatLng(lat, lon);
          _geoCache[lower] = ll;
          return ll;
        }
      }
    } catch (_) {}
    return null;
  }
}
