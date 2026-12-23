import 'dart:async';

import 'package:fl_clash/common/common.dart';
import 'package:fl_clash/providers/action.dart';
import 'package:fl_clash/providers/ios_tunnel.dart';
import 'package:fl_clash/state.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:prism_ui/banner.dart';

/// The options a running packet tunnel lacks until it starts again.
final _restartTargetProvider = Provider.autoDispose<String?>((ref) {
  final running = ref.watch(iosTunnelRunningOptionsProvider);
  final wanted = ref.watch(iosTunnelOptionsProvider).value;
  return running == null || running == wanted ? null : wanted;
});

/// Offers a restart when a setting the tunnel reads as it starts has changed,
/// as `VpnManager` does on Android.
class IosTunnelManager extends ConsumerStatefulWidget {
  final Widget child;

  const IosTunnelManager({super.key, required this.child});

  @override
  ConsumerState<IosTunnelManager> createState() => _IosTunnelManagerState();
}

class _IosTunnelManagerState extends ConsumerState<IosTunnelManager> {
  @override
  void initState() {
    super.initState();
    ref.listenManual(_restartTargetProvider, (previous, next) {
      if (next != null && next != previous) {
        _offerRestart(next);
      }
    });
  }

  void _offerRestart(String target) {
    dialogs.showBanner(
      currentAppLocalizations.vpnConfigChangeDetected,
      level: BannerLevel.warning,
      onTap: () {
        if (!mounted || ref.read(_restartTargetProvider) != target) return;
        unawaited(globalState.safeRun(_restart));
      },
    );
  }

  Future<void> _restart() async {
    final action = ref.read(setupActionProvider.notifier);
    if (await action.setRunning(false)) {
      await action.setRunning(true);
    }
  }

  @override
  Widget build(BuildContext context) => widget.child;
}
