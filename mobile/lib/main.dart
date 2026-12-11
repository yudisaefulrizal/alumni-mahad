import 'package:flutter/material.dart';
import 'screens/auth_screen.dart';
import 'screens/home_shell.dart';
import 'services/api_client.dart';
import 'theme/app_theme.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const AlumniAlYusroApp());
}

class AlumniAlYusroApp extends StatefulWidget {
  const AlumniAlYusroApp({super.key});

  @override
  State<AlumniAlYusroApp> createState() => _AlumniAlYusroAppState();
}

class _AlumniAlYusroAppState extends State<AlumniAlYusroApp> {
  bool _checking = true;
  Map<String, dynamic>? _user;

  @override
  void initState() {
    super.initState();
    _bootstrap();
  }

  Future<void> _bootstrap() async {
    await ApiClient.loadToken();
    if (ApiClient.hasToken) {
      try {
        final me = await ApiClient.get('/auth/me');
        _user = Map<String, dynamic>.from(me as Map);
      } catch (_) {
        await ApiClient.clearToken();
        _user = null;
      }
    }
    if (mounted) setState(() => _checking = false);
  }

  Future<void> _logout() async {
    try {
      await ApiClient.post('/auth/logout', {});
    } catch (_) {}
    await ApiClient.clearToken();
    if (mounted) setState(() => _user = null);
  }

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Alumni AL Yusro',
      debugShowCheckedModeBanner: false,
      theme: AppTheme.light,
      home: _checking
          ? const Scaffold(body: Center(child: CircularProgressIndicator()))
          : _user == null
              ? AuthScreen(
                  onAuthenticated: (u) => setState(() => _user = u),
                )
              : HomeShell(
                  user: _user!,
                  onLogout: _logout,
                  onUserUpdated: (u) => setState(() => _user = u),
                ),
    );
  }
}
