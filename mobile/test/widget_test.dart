import 'package:flutter_test/flutter_test.dart';
import 'package:alumni_al_yusro/main.dart';

void main() {
  testWidgets('App builds smoke test', (WidgetTester tester) async {
    await tester.pumpWidget(const AlumniAlYusroApp());
    expect(find.byType(AlumniAlYusroApp), findsOneWidget);
  });
}
