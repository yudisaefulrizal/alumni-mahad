import 'package:flutter/material.dart';
import '../config/api_config.dart';
import '../theme/app_theme.dart';

class AlumniAvatar extends StatelessWidget {
  final String name;
  final String gender;
  final String avatarUrl;
  final double radius;

  const AlumniAvatar({
    super.key,
    required this.name,
    required this.gender,
    this.avatarUrl = '',
    this.radius = 22,
  });

  String get _initials {
    final parts = name.trim().split(RegExp(r'\s+')).where((e) => e.isNotEmpty).take(2).toList();
    if (parts.isEmpty) return 'A';
    return parts.map((e) => e[0].toUpperCase()).join();
  }

  @override
  Widget build(BuildContext context) {
    final bg = gender == 'akhwat' ? const Color(0xFF6D28D9) : AppTheme.primary;
    final fullUrl = ApiConfig.resolveMediaUrl(avatarUrl);
    if (fullUrl.isNotEmpty) {
      return CircleAvatar(
        radius: radius,
        backgroundColor: bg,
        backgroundImage: NetworkImage(fullUrl),
        onBackgroundImageError: (_, _) {},
      );
    }
    return CircleAvatar(
      radius: radius,
      backgroundColor: bg,
      child: Text(
        _initials,
        style: TextStyle(
          color: Colors.white,
          fontWeight: FontWeight.bold,
          fontSize: radius * 0.72,
        ),
      ),
    );
  }
}

class GenderBadge extends StatelessWidget {
  final String gender;
  const GenderBadge({super.key, required this.gender});

  @override
  Widget build(BuildContext context) {
    final isAkhwat = gender == 'akhwat';
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
      decoration: BoxDecoration(
        color: isAkhwat ? const Color(0xFFF3E8FF) : const Color(0xFFEFF6FF),
        borderRadius: BorderRadius.circular(999),
      ),
      child: Text(
        isAkhwat ? 'Akhwat' : 'Ikhwan',
        style: TextStyle(
          fontSize: 11,
          fontWeight: FontWeight.w600,
          color: isAkhwat ? const Color(0xFF6B21A8) : const Color(0xFF1E40AF),
        ),
      ),
    );
  }
}
