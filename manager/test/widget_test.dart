import 'package:flutter_test/flutter_test.dart';
import 'package:kosta_manager/main.dart';

void main() {
  testWidgets('menampilkan nama aplikasi', (tester) async {
    await tester.pumpWidget(const KostaApp());
    expect(find.text('Kosta Pengelola'), findsOneWidget);
  });
}
