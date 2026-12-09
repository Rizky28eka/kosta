import 'package:flutter/material.dart';

void main() => runApp(const KostaApp());

class KostaApp extends StatelessWidget {
  const KostaApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Kosta Pengelola',
      theme: ThemeData(colorSchemeSeed: Colors.deepPurple, useMaterial3: true),
      home: const Scaffold(body: Center(child: Text('Kosta Pengelola'))),
    );
  }
}
