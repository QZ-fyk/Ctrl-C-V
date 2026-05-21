use std::process::Command;

const REG_KEY: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const REG_VALUE: &str = "Ctrl C & V";

pub fn set_autostart(enable: bool) -> Result<(), String> {
    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe_path.to_string_lossy();

    if enable {
        Command::new("reg")
            .args([
                "ADD",
                REG_KEY,
                "/v",
                REG_VALUE,
                "/t",
                "REG_SZ",
                "/d",
                &exe,
                "/f",
            ])
            .output()
            .map_err(|e| format!("reg ADD failed: {}", e))?;
    } else {
        Command::new("reg")
            .args(["DELETE", REG_KEY, "/v", REG_VALUE, "/f"])
            .output()
            .map_err(|e| format!("reg DELETE failed: {}", e))?;
    }
    Ok(())
}
