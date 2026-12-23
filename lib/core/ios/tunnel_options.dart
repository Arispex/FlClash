import 'dart:convert';

import 'package:fl_clash/common/cidr.dart';
import 'package:fl_clash/models/clash_config.dart';

const _families = ['0.0.0.0/0', '::/0'];

const _extensionMtu = 4064;

const _systemRoutes = ['0.0.0.0/8', 'fe80::/10', 'ff00::/8'];

/// Read by `TunnelOptions` in Shared.swift; ios-fork.md has the reasons.
String encodeTunnelOptions({
  required int mtu,
  required String congestionController,
  required List<String> routeAddress,
}) {
  final included = [
    for (final family in _families)
      if (routeAddress.any((cidr) => cidr.contains(':') == (family == '::/0')))
        family,
  ];
  return jsonEncode({
    'mtu': mtu == defaultTunMtu ? _extensionMtu : mtu,
    'congestionController': congestionController,
    'includedRoutes': included,
    'excludedRoutes': subtractCidrs(included, [
      ...routeAddress,
      ..._systemRoutes,
    ]),
  });
}
