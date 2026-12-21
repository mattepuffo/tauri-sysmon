use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct InstalledApp {
    pub name: String,
    pub version: Option<String>,
    pub publisher: Option<String>,
}

#[cfg(target_os = "windows")]
pub fn list_apps() -> Vec<InstalledApp> {
    use winreg::{enums::*, RegKey};

    let path = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
    let wow = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
    let mut out = vec![];
    for (hive, p) in [
        (HKEY_LOCAL_MACHINE, path),
        (HKEY_LOCAL_MACHINE, wow),
        (HKEY_CURRENT_USER, path),
    ] {
        let Ok(root) = RegKey::predef(hive).open_subkey(p) else {
            continue;
        };

        for k in root.enum_keys().flatten() {
            let Ok(sub) = root.open_subkey(&k) else {
                continue;
            };

            let Ok(name) = sub.get_value::<String, _>("DisplayName") else {
                continue;
            };

            out.push(InstalledApp {
                name,
                version: sub.get_value("DisplayVersion").ok(),
                publisher: sub.get_value("Publisher").ok(),
            });
        }
    }
    out
}

#[cfg(target_os = "macos")]
pub fn list_apps() -> Vec<InstalledApp> {
    let mut out = vec![];
    let home = std::env::var("HOME").unwrap_or_default();
    for dir in [
        "/Applications".into(),
        "/System/Applications".into(),
        format!("{home}/Applications"),
    ] {
        let Ok(rd) = std::fs::read_dir(dir) else {
            continue;
        };

        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "app") {
                let info = plist::Value::from_file(p.join("Contents/Info.plist")).ok();
                let d = info.as_ref().and_then(|v| v.as_dictionary());

                let get = |k: &str| {
                    d.and_then(|d| d.get(k))
                        .and_then(|v| v.as_string())
                        .map(String::from)
                };

                out.push(InstalledApp {
                    name: get("CFBundleDisplayName")
                        .or(get("CFBundleName"))
                        .unwrap_or_else(|| p.file_stem().unwrap().to_string_lossy().into()),
                    version: get("CFBundleShortVersionString"),
                    publisher: None,
                });
            }
        }
    }
    out
}

#[cfg(target_os = "linux")]
pub fn list_apps() -> Vec<InstalledApp> {
    use std::{collections::HashSet, fs, path::PathBuf};
    let home = std::env::var("HOME").unwrap_or_default();

    // le directory utente per prime: sovrascrivono quelle di sistema
    let dirs = [
        format!("{home}/.local/share/applications"),
        format!("{home}/.local/share/flatpak/exports/share/applications"),
        "/var/lib/flatpak/exports/share/applications".into(),
        "/var/lib/snapd/desktop/applications".into(),
        "/usr/local/share/applications".into(),
        "/usr/share/applications".into(),
    ];

    let mut seen = HashSet::new();
    let mut out = vec![];

    for dir in dirs {
        let Ok(rd) = fs::read_dir(PathBuf::from(dir)) else {
            continue;
        };

        for e in rd.flatten() {
            let p = e.path();
            if !p.extension().is_some_and(|x| x == "desktop") {
                continue;
            }

            let id = e.file_name().to_string_lossy().into_owned();

            if !seen.insert(id) {
                continue;
            }

            if let Some(app) = parse_desktop(&p) {
                out.push(app);
            }
        }
    }

    out
}

#[cfg(target_os = "linux")]
fn parse_desktop(path: &std::path::Path) -> Option<InstalledApp> {
    let text = std::fs::read_to_string(path).ok()?;
    let (mut name, mut hidden, mut is_app, mut in_entry) = (None, false, false, false);
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }

        if !in_entry {
            continue;
        }

        if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "Name" => name = Some(v.trim().to_string()), // solo senza locale
                "Type" => is_app = v.trim() == "Application",
                "NoDisplay" | "Hidden" => {
                    if v.trim() == "true" {
                        hidden = true
                    }
                }
                _ => {}
            }
        }
    }

    if hidden || !is_app {
        return None;
    }

    Some(InstalledApp {
        name: name?,
        version: None,
        publisher: None,
    })
}

#[cfg(target_os = "linux")]
pub fn list_packages() -> Vec<InstalledApp> {
    use std::process::Command;
    let run = |cmd: &str, args: &[&str]| {
        Command::new(cmd)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };

    if let Some(s) = run(
        "dpkg-query",
        &["-W", "-f=${db:Status-Abbrev}\t${Package}\t${Version}\n"],
    ) {
        return s
            .lines()
            .filter_map(|l| {
                let mut p = l.split('\t');
                if p.next()?.trim() != "ii" {
                    return None;
                } // solo installati
                Some(InstalledApp {
                    name: p.next()?.into(),
                    version: p.next().map(Into::into),
                    publisher: None,
                })
            })
            .collect();
    }

    if let Some(s) = run(
        "rpm",
        &["-qa", "--qf", "%{NAME}\t%{VERSION}-%{RELEASE}\t%{VENDOR}\n"],
    ) {
        return s
            .lines()
            .filter_map(|l| {
                let mut p = l.split('\t');
                Some(InstalledApp {
                    name: p.next()?.into(),
                    version: p.next().map(Into::into),
                    publisher: p.next().filter(|v| *v != "(none)").map(Into::into),
                })
            })
            .collect();
    }

    if let Some(s) = run("pacman", &["-Q"]) {
        return s
            .lines()
            .filter_map(|l| {
                let mut p = l.split_whitespace();
                Some(InstalledApp {
                    name: p.next()?.into(),
                    version: p.next().map(Into::into),
                    publisher: None,
                })
            })
            .collect();
    }

    vec![]
}

/// Versione vuota per gli altri OS
#[cfg(not(target_os = "linux"))]
pub fn list_packages() -> Vec<InstalledApp> {
    vec![]
}