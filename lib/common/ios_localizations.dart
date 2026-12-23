import 'package:fl_clash/enum/enum.dart';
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

/// The user's next step at [trust], with iOS's own menu names in each language.
String iosCertificateTip(AppLocalizations localizations, MitmTrust? trust) {
  final (install, enable, remove) = switch (localizations) {
    AppLocalizationsZh() => (
      '在 Safari 中允许下载描述文件，到“设置 › 通用 › VPN与设备管理”安装，'
          '再到“设置 › 通用 › 关于本机 › 证书信任设置”打开完全信任。',
      '描述文件已安装。请到“设置 › 通用 › 关于本机 › 证书信任设置”打开完全信任。',
      '要移除证书，请到“设置 › 通用 › VPN与设备管理”删除描述文件。',
    ),
    AppLocalizationsJa() => (
      'Safari でプロファイルのダウンロードを許可し、「設定 › 一般 › VPNとデバイス管理」でインストールしてから、'
          '「設定 › 一般 › 情報 › 証明書信頼設定」で完全な信頼を有効にしてください。',
      'プロファイルはインストール済みです。「設定 › 一般 › 情報 › 証明書信頼設定」で'
          '完全な信頼を有効にしてください。',
      '証明書を削除するには、「設定 › 一般 › VPNとデバイス管理」でプロファイルを削除してください。',
    ),
    AppLocalizationsKo() => (
      'Safari에서 프로파일 다운로드를 허용하고 ‘설정 › 일반 › VPN 및 기기 관리’에서 설치한 다음, '
          '‘설정 › 일반 › 정보 › 인증서 신뢰 설정’에서 전체 신뢰를 켜세요.',
      '프로파일이 설치되었습니다. ‘설정 › 일반 › 정보 › 인증서 신뢰 설정’에서 '
          '전체 신뢰를 켜세요.',
      '인증서를 제거하려면 ‘설정 › 일반 › VPN 및 기기 관리’에서 프로파일을 삭제하세요.',
    ),
    AppLocalizationsRu() => (
      'Разрешите загрузку профиля в Safari, установите его в разделе '
          '«Настройки › Основные › VPN и управление устройством», затем включите '
          'полное доверие в разделе «Настройки › Основные › Об этом устройстве › '
          'Доверие сертификатам».',
      'Профиль установлен. Включите полное доверие в разделе «Настройки › '
          'Основные › Об этом устройстве › Доверие сертификатам».',
      'Чтобы удалить сертификат, удалите профиль в разделе «Настройки › '
          'Основные › VPN и управление устройством».',
    ),
    AppLocalizationsEs() => (
      'Permite la descarga del perfil en Safari, instálalo en «Ajustes › '
          'General › VPN y gestión de dispositivos» y activa la confianza total '
          'en «Ajustes › General › Información › Certificados de confianza».',
      'El perfil está instalado. Activa la confianza total en «Ajustes › '
          'General › Información › Certificados de confianza».',
      'Para eliminar el certificado, borra el perfil en «Ajustes › General › '
          'VPN y gestión de dispositivos».',
    ),
    AppLocalizationsFr() => (
      'Autorisez le téléchargement du profil dans Safari, installez-le dans '
          '« Réglages › Général › VPN et gestion de l’appareil », puis activez la '
          'confiance totale dans « Réglages › Général › Informations › Réglages '
          'des certificats ».',
      'Le profil est installé. Activez la confiance totale dans « Réglages › '
          'Général › Informations › Réglages des certificats ».',
      'Pour retirer le certificat, supprimez le profil dans « Réglages › '
          'Général › VPN et gestion de l’appareil ».',
    ),
    _ => (
      'Allow the profile download in Safari, install it in Settings › General › '
          'VPN & Device Management, then turn on full trust in Settings › '
          'General › About › Certificate Trust Settings.',
      'The profile is installed. Turn on full trust in Settings › General › '
          'About › Certificate Trust Settings.',
      'To remove the certificate, delete its profile in Settings › General › '
          'VPN & Device Management.',
    ),
  };
  return switch (trust) {
    MitmTrust.ready => remove,
    MitmTrust.untrusted => enable,
    _ => install,
  };
}

mixin _IosName on AppLocalizations {
  String _named(String text) => text.replaceAll(_upstreamName, _iosName);

  @override
  String get disclaimerDesc => _named(super.disclaimerDesc);

  @override
  String get initFailedTip => _named(super.initFailedTip);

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
  String get regenerateCertificateTip => _named(super.regenerateCertificateTip);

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
