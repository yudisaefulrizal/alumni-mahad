import 'package:flutter/material.dart';
import '../services/region_service.dart';

class RegionPicker extends StatefulWidget {
  final String initialProvince;
  final String initialCity;
  final String initialCountry;
  final void Function(String province, String city, String country) onChanged;

  const RegionPicker({
    super.key,
    this.initialProvince = '',
    this.initialCity = '',
    this.initialCountry = 'Indonesia',
    required this.onChanged,
  });

  @override
  State<RegionPicker> createState() => _RegionPickerState();
}

class _RegionPickerState extends State<RegionPicker> {
  bool _loaded = false;
  String? _selectedProvCode;
  String _selectedCity = '';
  bool _abroad = false;
  final _manualCityCtrl = TextEditingController();

  @override
  void initState() {
    super.initState();
    _init();
  }

  Future<void> _init() async {
    await RegionService.ensureLoaded();
    if (!mounted) return;
    if (widget.initialCountry.isNotEmpty &&
        widget.initialCountry.toLowerCase() != 'indonesia') {
      _abroad = true;
      _selectedProvCode = '__abroad__';
      _manualCityCtrl.text = widget.initialCity;
    } else if (widget.initialProvince.isNotEmpty) {
      final match = RegionService.provinces.where(
        (p) => p.name.toLowerCase() == widget.initialProvince.toLowerCase(),
      );
      if (match.isNotEmpty) {
        _selectedProvCode = match.first.code;
        _selectedCity = widget.initialCity;
      }
    }
    setState(() => _loaded = true);
  }

  @override
  void dispose() {
    _manualCityCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    if (!_loaded) {
      return const Padding(
        padding: EdgeInsets.symmetric(vertical: 8),
        child: LinearProgressIndicator(),
      );
    }

    final cities = (_selectedProvCode != null && _selectedProvCode != '__abroad__')
        ? RegionService.citiesForProvince(_selectedProvCode!)
        : <RegionCity>[];

    return Column(
      children: [
        DropdownButtonFormField<String>(
          initialValue: _selectedProvCode,
          isExpanded: true,
          decoration: const InputDecoration(labelText: 'Provinsi / Wilayah'),
          items: [
            ...RegionService.provinces.map(
              (p) => DropdownMenuItem(value: p.code, child: Text(p.name)),
            ),
            const DropdownMenuItem(
              value: '__abroad__',
              child: Text('Luar Negeri / Lainnya'),
            ),
          ],
          onChanged: (val) {
            setState(() {
              _selectedProvCode = val;
              _abroad = val == '__abroad__';
              _selectedCity = '';
            });
            if (_abroad) {
              widget.onChanged('Luar Negeri', _manualCityCtrl.text.trim(), '');
            } else {
              final pName = RegionService.provinces
                  .firstWhere((p) => p.code == val)
                  .name;
              widget.onChanged(pName, '', 'Indonesia');
            }
          },
        ),
        const SizedBox(height: 10),
        if (_abroad)
          TextFormField(
            controller: _manualCityCtrl,
            decoration: const InputDecoration(
              labelText: 'Kota Domisili (Luar Negeri)',
              hintText: 'Contoh: Madinah / Kairo',
            ),
            onChanged: (v) => widget.onChanged('Luar Negeri', v.trim(), ''),
          )
        else
          DropdownButtonFormField<String>(
            initialValue: cities.any((c) => c.name == _selectedCity) ? _selectedCity : null,
            isExpanded: true,
            decoration: const InputDecoration(labelText: 'Kabupaten / Kota'),
            items: cities
                .map((c) => DropdownMenuItem(value: c.name, child: Text(c.name)))
                .toList(),
            onChanged: (val) {
              setState(() => _selectedCity = val ?? '');
              final pName = _selectedProvCode == null
                  ? ''
                  : RegionService.provinces
                      .firstWhere((p) => p.code == _selectedProvCode)
                      .name;
              widget.onChanged(pName, _selectedCity, 'Indonesia');
            },
          ),
      ],
    );
  }
}
