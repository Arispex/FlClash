import 'dart:convert';

import 'package:fl_clash/enum/enum.dart';
import 'package:fl_clash/models/models.dart';
import 'package:flutter/services.dart';

import 'constant.dart';
import 'mitm_trust.dart';

/// iOS takes a CA only as a profile Safari downloads, which the user installs
/// and then trusts in Settings.
class IosMitmTrustStore implements MitmTrustStore {
  const IosMitmTrustStore();

  static const _channel = MethodChannel('$packageName/ios_core');

  @override
  Future<MitmTrustCheck> check(
    MitmCertificate ca,
    Future<String> Function() issueLeaf,
  ) async {
    final trusted = await _channel.invokeMethod<bool>('trusts', {
      'host': mitmCheckHost,
      'leaf': Uint8List.fromList(_firstDer(await issueLeaf())),
      'ca': Uint8List.fromList(mitmCertificateDer(ca)),
    });
    return MitmTrustCheck(
      trusted == true ? MitmTrust.ready : MitmTrust.notInstalled,
    );
  }

  static List<int> _firstDer(String pem) {
    const end = '-----END CERTIFICATE-----';
    final body = const LineSplitter()
        .convert(pem.substring(0, pem.indexOf(end)))
        .where((line) => !line.startsWith('-----'))
        .join();
    return base64.decode(body.trim());
  }

  @override
  Future<MitmInstallOutcome> install(MitmCertificate ca) async {
    await _channel.invokeMethod<void>(
      'installCertificate',
      Uint8List.fromList(mitmCertificateDer(ca)),
    );
    return MitmInstallOutcome.prompted;
  }

  @override
  Future<MitmRemoveOutcome> remove(MitmCertificate ca) async =>
      MitmRemoveOutcome.userStore;
}
