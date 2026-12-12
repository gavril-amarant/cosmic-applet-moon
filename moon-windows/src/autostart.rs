use std::env;
use winreg::RegKey;
use winreg::enums::*;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APP_NAME: &str = "MoonPhaseTray";

pub fn is_autostart_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu.open_subkey(RUN_KEY)
        .and_then(|key| key.get_value::<String, _>(APP_NAME))
        .is_ok()
}

pub fn set_autostart(enabled: bool) {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok((key, _)) = hkcu.create_subkey(RUN_KEY) {
        if enabled {
            if let Ok(exe_path) = env::current_exe() {
                let quoted = format!("\"{}\"", exe_path.display());
                let _ = key.set_value(APP_NAME, &quoted);
            }
        } else {
            let _ = key.delete_value(APP_NAME);
        }
    }
}


