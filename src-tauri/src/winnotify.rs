//! Windows zeigt Toast-Benachrichtigungen nur für Apps, deren AppUserModelID
//! bekannt ist. Der Installer legt dafür eine Startmenü-Verknüpfung an; die
//! portable Version hat keine. Deshalb tragen wir die ID beim Start unter
//! `HKCU\Software\Classes\AppUserModelId\<identifier>` ein (Anzeigename und
//! Symbol). Das braucht keine Administratorrechte.

#[cfg(windows)]
pub fn register(identifier: &str, data_dir: &std::path::Path) -> Result<(), String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let icon = data_dir.join("notification-icon.png");
    if !icon.exists() {
        std::fs::write(&icon, include_bytes!("../icons/128x128.png")).map_err(|e| e.to_string())?;
    }
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(format!(r"Software\Classes\AppUserModelId\{identifier}"))
        .map_err(|e| e.to_string())?;
    key.set_value("DisplayName", &"Briefkarsten Neu").map_err(|e| e.to_string())?;
    key.set_value("IconUri", &icon.display().to_string()).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(not(windows))]
pub fn register(_identifier: &str, _data_dir: &std::path::Path) -> Result<(), String> {
    Ok(())
}
