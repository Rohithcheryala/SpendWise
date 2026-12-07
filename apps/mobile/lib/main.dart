import 'package:flutter/material.dart';
import 'package:mobile/src/rust/api.dart';
import 'package:mobile/src/rust/frb_generated.dart';
import 'package:mobile/src/screens/device_sync_screen.dart';

Future<void> main() async {
  await RustLib.init();
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'SpendWise',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: Colors.deepPurple),
        useMaterial3: true,
      ),
      home: const DeviceSyncScreen(),
    );
  }
}
