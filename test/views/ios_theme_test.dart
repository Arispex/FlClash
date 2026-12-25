import 'package:fl_clash/common/constant.dart';
import 'package:fl_clash/providers/config.dart';
import 'package:fl_clash/views/theme_color.dart';
import 'package:fl_clash/widgets/widgets.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';

import '../helpers/test_app.dart';

void main() {
  Future<void> pumpColors(WidgetTester tester, List<int> colors) async {
    final container = ProviderContainer();
    addTearDown(container.dispose);
    container.listen(themeSettingProvider, (_, _) {});
    container
        .read(themeSettingProvider.notifier)
        .update(
          (state) => state.copyWith(primaryColor: null, primaryColors: colors),
        );
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const TestApp(
          child: ThemePrimaryColorItem(hasSystemColor: false),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  Finder swatch(String label) => find.byWidgetPredicate(
    (widget) => widget is Semantics && widget.properties.label == label,
  );

  void expectDefaultSelected(WidgetTester tester) {
    expect(swatch('Follow system'), findsNothing);
    expect(
      tester.getSemantics(swatch(const Color(defaultPrimaryColor).hex)),
      isSemantics(isSelected: true),
    );
  }

  testWidgets('without a system color the default takes the place of none', (
    tester,
  ) async {
    await pumpColors(tester, defaultPrimaryColors);
    expectDefaultSelected(tester);
    expect(find.byTooltip('Reset'), findsNothing);
  });

  testWidgets('the default stays shown once it is off the list', (
    tester,
  ) async {
    await pumpColors(tester, const [0xFF0000FF]);
    expectDefaultSelected(tester);
  });
}
