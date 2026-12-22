import Flutter
import UIKit

@main
@objc class AppDelegate: FlutterAppDelegate, FlutterImplicitEngineDelegate {
  private var core: CorePlugin?

  func didInitializeImplicitFlutterEngine(_ engineBridge: FlutterImplicitEngineBridge) {
    GeneratedPluginRegistrant.register(with: engineBridge.pluginRegistry)
    if let registrar = engineBridge.pluginRegistry.registrar(forPlugin: "CorePlugin") {
      core = CorePlugin(messenger: registrar.messenger())
      registrar.register(
        NativeTabBarFactory(messenger: registrar.messenger()), withId: NativeTabBarFactory.viewType)
    }
  }
}
