import 'package:flutter/material.dart';
import '../theme/app_theme.dart';
import 'directory_tab.dart';
import 'distribution_tab.dart';
import 'feed_tab.dart';
import 'profile_screen.dart';

class HomeShell extends StatefulWidget {
  final Map<String, dynamic> user;
  final VoidCallback onLogout;
  final void Function(Map<String, dynamic>) onUserUpdated;

  const HomeShell({
    super.key,
    required this.user,
    required this.onLogout,
    required this.onUserUpdated,
  });

  @override
  State<HomeShell> createState() => _HomeShellState();
}

class _HomeShellState extends State<HomeShell> {
  int _index = 0;

  @override
  Widget build(BuildContext context) {
    final pages = [
      FeedTab(currentUser: widget.user),
      DirectoryTab(currentUser: widget.user),
      DistributionTab(currentUser: widget.user),
      ProfileScreen(
        currentUser: widget.user,
        onLogout: widget.onLogout,
        onProfileUpdated: widget.onUserUpdated,
      ),
    ];

    return Scaffold(
      appBar: AppBar(
        title: Row(
          children: [
            Image.asset('assets/logo-al-yusro.png', height: 30),
            const SizedBox(width: 8),
            const Text(
              'Alumni AL Yusro',
              style: TextStyle(
                color: AppTheme.primary,
                fontWeight: FontWeight.bold,
                fontSize: 18,
              ),
            ),
          ],
        ),
      ),
      body: pages[_index],
      bottomNavigationBar: NavigationBar(
        selectedIndex: _index,
        onDestinationSelected: (i) => setState(() => _index = i),
        destinations: const [
          NavigationDestination(
            icon: Icon(Icons.home_outlined),
            selectedIcon: Icon(Icons.home),
            label: 'Linimasa',
          ),
          NavigationDestination(
            icon: Icon(Icons.search),
            selectedIcon: Icon(Icons.manage_search),
            label: 'Direktori',
          ),
          NavigationDestination(
            icon: Icon(Icons.location_on_outlined),
            selectedIcon: Icon(Icons.location_on),
            label: 'Sebaran',
          ),
          NavigationDestination(
            icon: Icon(Icons.person_outline),
            selectedIcon: Icon(Icons.person),
            label: 'Profil',
          ),
        ],
      ),
    );
  }
}
