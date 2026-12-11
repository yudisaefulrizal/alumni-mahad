import 'dart:convert';
import 'package:http/http.dart' as http;
import 'package:image_picker/image_picker.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../config/api_config.dart';

class ApiException implements Exception {
  final String message;
  final int statusCode;
  ApiException(this.message, this.statusCode);

  @override
  String toString() => message;
}

class ApiClient {
  static const _tokenKey = 'alumni_jwt_token';
  static String? _token;

  static Future<void> loadToken() async {
    final prefs = await SharedPreferences.getInstance();
    _token = prefs.getString(_tokenKey);
  }

  static Future<void> saveToken(String token) async {
    _token = token;
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_tokenKey, token);
  }

  static Future<void> clearToken() async {
    _token = null;
    final prefs = await SharedPreferences.getInstance();
    await prefs.remove(_tokenKey);
  }

  static bool get hasToken => _token != null && _token!.isNotEmpty;

  static Map<String, String> _headers({bool jsonBody = false}) {
    final h = <String, String>{};
    if (jsonBody) h['Content-Type'] = 'application/json';
    if (_token != null && _token!.isNotEmpty) {
      h['Authorization'] = 'Bearer $_token';
    }
    return h;
  }

  static dynamic _handleResponse(http.Response res) {
    final text = utf8.decode(res.bodyBytes);
    dynamic data;
    try {
      data = text.isNotEmpty ? jsonDecode(text) : null;
    } catch (_) {
      data = {'message': text};
    }
    if (res.statusCode < 200 || res.statusCode >= 300) {
      final msg = (data is Map)
          ? (data['error'] ?? data['message'] ?? 'HTTP ${res.statusCode}')
          : 'HTTP ${res.statusCode}';
      throw ApiException(msg.toString(), res.statusCode);
    }
    return data;
  }

  static Future<dynamic> get(String path) async {
    final res = await http.get(
      Uri.parse('${ApiConfig.apiBase}$path'),
      headers: _headers(),
    );
    return _handleResponse(res);
  }

  static Future<dynamic> post(String path, Map<String, dynamic> body) async {
    final res = await http.post(
      Uri.parse('${ApiConfig.apiBase}$path'),
      headers: _headers(jsonBody: true),
      body: jsonEncode(body),
    );
    return _handleResponse(res);
  }

  static Future<dynamic> put(String path, Map<String, dynamic> body) async {
    final res = await http.put(
      Uri.parse('${ApiConfig.apiBase}$path'),
      headers: _headers(jsonBody: true),
      body: jsonEncode(body),
    );
    return _handleResponse(res);
  }

  static Future<dynamic> delete(String path) async {
    final res = await http.delete(
      Uri.parse('${ApiConfig.apiBase}$path'),
      headers: _headers(),
    );
    return _handleResponse(res);
  }

  static Future<Map<String, dynamic>> uploadImage(XFile file) async {
    final req = http.MultipartRequest(
      'POST',
      Uri.parse('${ApiConfig.apiBase}/uploads/image'),
    );
    if (_token != null && _token!.isNotEmpty) {
      req.headers['Authorization'] = 'Bearer $_token';
    }
    final bytes = await file.readAsBytes();
    req.files.add(
      http.MultipartFile.fromBytes('file', bytes, filename: file.name),
    );
    final streamed = await req.send();
    final res = await http.Response.fromStream(streamed);
    return Map<String, dynamic>.from(_handleResponse(res) as Map);
  }
}
