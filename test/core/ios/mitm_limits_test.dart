import 'package:fl_clash/common/recipe.dart';
import 'package:fl_clash/models/models.dart';
import 'package:flutter_test/flutter_test.dart';

Map<Object?, Object?>? _limits(String os, {int? captureEntries}) {
  final patch = recipePatchOf(
    PatchInputs(
      patchConfig: PatchClashConfig(
        mitm: Mitm(enable: true, captureEntries: captureEntries),
      ),
      appendSystemDns: false,
      os: os,
      defaultUA: 'FlClash-Test',
    ),
  );
  final mitm = patch.singleWhere(
    (entry) => entry.path.length == 1 && entry.path.single == 'mitm',
  );
  return (mitm.value! as Map)['limits'] as Map?;
}

void main() {
  test('MITM on iOS fits the 50 MiB the packet tunnel has', () {
    final limits = _limits('ios')!;
    final held = [
      'body-buffer',
      'script-memory',
      'capture-bytes',
    ].map((key) => limits[key]! as int).reduce((a, b) => a + b);

    expect(held, lessThanOrEqualTo(12 << 20));
    expect(limits['max-body-size'], lessThanOrEqualTo(1 << 20));
    expect(limits['script-concurrency'], 1);
    expect(_limits('macos'), isNull);
  });

  test('the capture limit the user picked joins them', () {
    final limits = _limits('ios', captureEntries: 500)!;

    expect(limits['capture-entries'], 500);
    expect(limits['body-buffer'], isNotNull);
  });
}
