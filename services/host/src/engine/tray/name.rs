use std::sync::LazyLock;

use objc2_foundation::{ns_string, NSBundle, NSString};

pub(super) static NAME: LazyLock<String> = LazyLock::new(|| {
    let name = NSBundle::mainBundle().objectForInfoDictionaryKey(ns_string!("CFBundleName"));
    let name = name.and_then(|name| name.downcast::<NSString>().ok());
    name.map_or_else(|| "SwiftFlClash".into(), |name| name.to_string())
});
