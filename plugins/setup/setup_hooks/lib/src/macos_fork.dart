import 'dart:io';

import 'package:path/path.dart' as p;

import 'ios_core_patches.dart';
import 'options.dart';
import 'util.dart';

/// The fork's Core for macOS: patched as the one for iOS, and told apart from upstream's by its name and id.
Future<({String workspace, BuildConfig config, List<String> patches})>
macosFork(String rootDir, BuildConfig config) async {
  final fork = File(p.join(rootDir, 'macos', 'Fork', 'Fork.xcconfig'));
  final settings = fork.readAsStringSync();
  String setting(String name) =>
      RegExp('^$name = (.+)\$', multiLine: true).firstMatch(settings)![1]!;
  final patches = Directory(p.join(rootDir, 'ios', 'Core', 'patches'));
  return (
    workspace: await patchedConcord(
      rootDir,
      p.join(rootDir, concordDir),
      runCommandStream,
    ),
    config: BuildConfig(
      coreBundleId: '${setting('PRODUCT_BUNDLE_IDENTIFIER')}.core',
      productName: setting('PRODUCT_NAME'),
      helperDir: config.helperDir,
    ),
    patches: [
      fork.path,
      for (final file in patches.listSync(recursive: true).whereType<File>())
        file.path,
    ],
  );
}
