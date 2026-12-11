import 'package:flutter/material.dart';
import '../services/api_client.dart';
import '../theme/app_theme.dart';
import '../widgets/region_picker.dart';
import 'privacy_policy_screen.dart';

class AuthScreen extends StatefulWidget {
  final void Function(Map<String, dynamic> user) onAuthenticated;
  const AuthScreen({super.key, required this.onAuthenticated});

  @override
  State<AuthScreen> createState() => _AuthScreenState();
}

class _AuthScreenState extends State<AuthScreen> {
  bool _isRegister = false;
  bool _loading = false;
  bool _acceptedPrivacy = false;
  String _gender = 'ikhwan';
  String _province = '';
  String _city = '';
  String _country = 'Indonesia';

  final _formKey = GlobalKey<FormState>();
  final _emailCtrl = TextEditingController();
  final _passCtrl = TextEditingController();
  final _nameCtrl = TextEditingController();
  final _yearCtrl = TextEditingController(text: '2020');
  final _instCtrl = TextEditingController();

  @override
  void dispose() {
    _emailCtrl.dispose();
    _passCtrl.dispose();
    _nameCtrl.dispose();
    _yearCtrl.dispose();
    _instCtrl.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    if (!_formKey.currentState!.validate()) return;
    if (_isRegister && !_acceptedPrivacy) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Anda wajib menyetujui Kebijakan Privasi & Ketentuan Komunitas'),
        ),
      );
      return;
    }

    setState(() => _loading = true);
    try {
      final Map<String, dynamic> res;
      if (_isRegister) {
        res = Map<String, dynamic>.from(await ApiClient.post('/auth/register', {
          'email': _emailCtrl.text.trim(),
          'password': _passCtrl.text,
          'full_name': _nameCtrl.text.trim(),
          'gender': _gender,
          'graduation_year': int.tryParse(_yearCtrl.text.trim()) ?? 2020,
          'province': _province,
          'city': _city,
          'country': _country.isEmpty ? 'Luar Negeri' : _country,
          'current_institution': _instCtrl.text.trim(),
          'accepted_privacy_policy': true,
        }) as Map);
      } else {
        res = Map<String, dynamic>.from(await ApiClient.post('/auth/login', {
          'email': _emailCtrl.text.trim(),
          'password': _passCtrl.text,
        }) as Map);
      }
      await ApiClient.saveToken(res['token'] as String);
      widget.onAuthenticated(Map<String, dynamic>.from(res['user'] as Map));
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text(e.toString())),
        );
      }
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(20),
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 440),
              child: Card(
                child: Padding(
                  padding: const EdgeInsets.all(20),
                  child: Form(
                    key: _formKey,
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        Row(
                          children: [
                            Image.asset('assets/logo-al-yusro.png', height: 48),
                            const SizedBox(width: 12),
                            const Expanded(
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text(
                                    'Alumni AL Yusro',
                                    style: TextStyle(
                                      fontSize: 20,
                                      fontWeight: FontWeight.bold,
                                      color: AppTheme.primaryDark,
                                    ),
                                  ),
                                  Text(
                                    'Jejaring profesional & pengabdian alumni',
                                    style: TextStyle(fontSize: 12, color: AppTheme.textMuted),
                                  ),
                                ],
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 16),
                        SegmentedButton<bool>(
                          segments: const [
                            ButtonSegment(value: false, label: Text('Masuk')),
                            ButtonSegment(value: true, label: Text('Daftar')),
                          ],
                          selected: {_isRegister},
                          onSelectionChanged: (s) => setState(() => _isRegister = s.first),
                        ),
                        const SizedBox(height: 16),
                        if (_isRegister) ...[
                          TextFormField(
                            controller: _nameCtrl,
                            decoration: const InputDecoration(labelText: 'Nama Lengkap'),
                            validator: (v) =>
                                (v == null || v.trim().isEmpty) ? 'Wajib diisi' : null,
                          ),
                          const SizedBox(height: 10),
                        ],
                        TextFormField(
                          controller: _emailCtrl,
                          keyboardType: TextInputType.emailAddress,
                          decoration: const InputDecoration(labelText: 'Email'),
                          validator: (v) =>
                              (v == null || !v.contains('@')) ? 'Email tidak valid' : null,
                        ),
                        const SizedBox(height: 10),
                        TextFormField(
                          controller: _passCtrl,
                          obscureText: true,
                          decoration: const InputDecoration(labelText: 'Kata Sandi'),
                          validator: (v) =>
                              (v == null || v.length < 8) ? 'Minimal 8 karakter' : null,
                        ),
                        if (_isRegister) ...[
                          const SizedBox(height: 10),
                          Row(
                            children: [
                              Expanded(
                                child: DropdownButtonFormField<String>(
                                  initialValue: _gender,
                                  decoration: const InputDecoration(labelText: 'Gender (Adab)'),
                                  items: const [
                                    DropdownMenuItem(value: 'ikhwan', child: Text('Ikhwan')),
                                    DropdownMenuItem(value: 'akhwat', child: Text('Akhwat')),
                                  ],
                                  onChanged: (v) => setState(() => _gender = v ?? 'ikhwan'),
                                ),
                              ),
                              const SizedBox(width: 10),
                              Expanded(
                                child: TextFormField(
                                  controller: _yearCtrl,
                                  keyboardType: TextInputType.number,
                                  decoration: const InputDecoration(labelText: 'Angkatan'),
                                ),
                              ),
                            ],
                          ),
                          const SizedBox(height: 10),
                          RegionPicker(
                            onChanged: (p, c, co) {
                              _province = p;
                              _city = c;
                              _country = co;
                            },
                          ),
                          const SizedBox(height: 10),
                          TextFormField(
                            controller: _instCtrl,
                            decoration: const InputDecoration(
                              labelText: 'Lembaga / Profesi Saat Ini',
                            ),
                          ),
                          const SizedBox(height: 8),
                          CheckboxListTile(
                            contentPadding: EdgeInsets.zero,
                            controlAffinity: ListTileControlAffinity.leading,
                            value: _acceptedPrivacy,
                            onChanged: (v) => setState(() => _acceptedPrivacy = v ?? false),
                            title: Wrap(
                              crossAxisAlignment: WrapCrossAlignment.center,
                              children: [
                                const Text(
                                  'Saya menyetujui ',
                                  style: TextStyle(fontSize: 13),
                                ),
                                GestureDetector(
                                  onTap: () => Navigator.push(
                                    context,
                                    MaterialPageRoute(
                                      builder: (_) => const PrivacyPolicyScreen(),
                                    ),
                                  ),
                                  child: const Text(
                                    'Kebijakan Privasi & Ketentuan',
                                    style: TextStyle(
                                      fontSize: 13,
                                      fontWeight: FontWeight.bold,
                                      color: AppTheme.primary,
                                      decoration: TextDecoration.underline,
                                    ),
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ],
                        const SizedBox(height: 14),
                        ElevatedButton(
                          onPressed: _loading ? null : _submit,
                          child: _loading
                              ? const SizedBox(
                                  height: 18,
                                  width: 18,
                                  child: CircularProgressIndicator(
                                    strokeWidth: 2,
                                    color: Colors.white,
                                  ),
                                )
                              : Text(_isRegister ? 'Daftar & Masuk' : 'Masuk ke Portal'),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
