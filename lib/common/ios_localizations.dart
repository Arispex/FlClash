import 'package:fl_clash/l10n/l10n.dart';
import 'package:fl_clash/l10n/l10n_en.dart';
import 'package:fl_clash/l10n/l10n_es.dart';
import 'package:fl_clash/l10n/l10n_fr.dart';
import 'package:fl_clash/l10n/l10n_ja.dart';
import 'package:fl_clash/l10n/l10n_ko.dart';
import 'package:fl_clash/l10n/l10n_ru.dart';
import 'package:fl_clash/l10n/l10n_zh.dart';
import 'package:flutter/widgets.dart';

const _upstreamName = 'FlClash';
const _iosName = 'SwiftFlClash';

/// The localizations of [locale], under the app's own name on iOS. The ARB
/// files stay upstream's, so a merge does not conflict in every language.
AppLocalizations localizationsOf(Locale locale, {required bool isIOS}) {
  final localizations = lookupAppLocalizations(locale);
  if (!isIOS) return localizations;
  return switch (localizations) {
    AppLocalizationsEn() => _IosEn(),
    AppLocalizationsEs() => _IosEs(),
    AppLocalizationsFr() => _IosFr(),
    AppLocalizationsJa() => _IosJa(),
    AppLocalizationsKo() => _IosKo(),
    AppLocalizationsRu() => _IosRu(),
    AppLocalizationsZh() => _IosZh(),
    _ => localizations,
  };
}

({String title, String desc}) iosAlwaysOn(
  AppLocalizations localizations,
) => switch (localizations) {
  AppLocalizationsZh() => (
    title: '始终开启',
    desc: '始终开启会在意外断开或设备重启后自动重连，手动停止时除外。',
  ),
  AppLocalizationsJa() => (
    title: '常時オン',
    desc: '常時オンは、手動で停止した場合を除き、予期しない切断やデバイスの再起動後に自動で再接続します。',
  ),
  AppLocalizationsKo() => (
    title: '항상 켜기',
    desc: '항상 켜기는 직접 중지한 경우를 제외하고 예기치 않은 끊김이나 기기 재시동 후 자동으로 다시 연결합니다.',
  ),
  AppLocalizationsRu() => (
    title: 'Всегда включено',
    desc:
        'Режим «Всегда включено» восстанавливает подключение после обрыва '
        'или перезагрузки устройства, если вы не остановили его сами.',
  ),
  AppLocalizationsEs() => (
    title: 'Siempre activo',
    desc:
        'Siempre activo restablece la conexión tras un corte inesperado o '
        'un reinicio del dispositivo, salvo que la detengas tú.',
  ),
  AppLocalizationsFr() => (
    title: 'Toujours actif',
    desc:
        'Toujours actif rétablit la connexion après une coupure inattendue '
        'ou un redémarrage de l’appareil, sauf si vous l’avez arrêtée.',
  ),
  _ => (
    title: 'Always on',
    desc:
        'Always on reconnects after an unexpected drop or a device restart, '
        'unless you stopped it yourself.',
  ),
};

mixin _IosName on AppLocalizations {
  String _named(String text) => text.replaceAll(_upstreamName, _iosName);

  @override
  String get captureTurnOnTip => _named(super.captureTurnOnTip);

  @override
  String get disclaimerDesc => _named(super.disclaimerDesc);

  @override
  String get initFailedTip => _named(super.initFailedTip);

  @override
  String get mcpNoteTunnel => _named(super.mcpNoteTunnel);

  @override
  String get mitmEnableTip => _named(super.mitmEnableTip);

  @override
  String get mitmNoCertificateTip => _named(super.mitmNoCertificateTip);

  @override
  String get mitmSkipAppOnly => _named(super.mitmSkipAppOnly);

  @override
  String get mitmSkipDeviceRule => _named(super.mitmSkipDeviceRule);

  @override
  String get mitmSkipManagedCa => _named(super.mitmSkipManagedCa);

  @override
  String get mitmSkipReflect => _named(super.mitmSkipReflect);

  @override
  String settingsNotCleared(Object error) =>
      _named(super.settingsNotCleared(error));

  @override
  String get tailnetStartHint => _named(super.tailnetStartHint);

  @override
  String get tailnetSuspendedDesc => _named(super.tailnetSuspendedDesc);

  @override
  String get writeToSystemDesc =>
      super.writeToSystemDesc.replaceAll('Android', 'iOS');

  @override
  String mitmClientSourceRisk(Object addresses) =>
      _named(super.mitmClientSourceRisk(addresses));

  @override
  String mitmDecryptHostTip(Object host) =>
      _named(super.mitmDecryptHostTip(host));
}

class _IosEn = AppLocalizationsEn with _IosName;

class _IosEs = AppLocalizationsEs with _IosName;

class _IosFr = AppLocalizationsFr with _IosName;

class _IosJa = AppLocalizationsJa with _IosName;

class _IosKo = AppLocalizationsKo with _IosName;

class _IosRu = AppLocalizationsRu with _IosName;

class _IosZh = AppLocalizationsZh with _IosName;
