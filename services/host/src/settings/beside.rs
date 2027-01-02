use std::path::Path;

use serde_json::{json, Value as Json};

const DEBUG: &str = "re.akae.swiftflclash.debug";
const PORT: u16 = 17890;

/// Keeps a new install of it off the other's port and shortcuts.
pub(super) fn start(mut settings: Json, data: &Path) -> Json {
    if data.ends_with(DEBUG) {
        settings["patchClashConfig"]["mixed-port"] = PORT.into();
        settings["hotKeyActions"] = json!([]);
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_app_under_test_starts_on_a_port_of_its_own() {
        let started = |id: &str| start(super::super::fresh(), &Path::new("/data").join(id));
        let (daily, debug) = (started("re.akae.swiftflclash"), started(DEBUG));
        assert_eq!(daily, super::super::fresh());
        assert_eq!(debug["patchClashConfig"]["mixed-port"], 17890);
        assert_eq!(debug["hotKeyActions"], json!([]));
    }
}
