//! Instalador Moon HyperDrive: mod de coches Fabric 1.20.1.
//! Elige perfil/launcher instalado o crea uno nuevo. Sin consola, OLED.
#![windows_subsystem = "windows"]
use moon_installers::*;
use std::fs;
use std::path::{Path, PathBuf};

const MOD_JAR: &[u8] = include_bytes!("../../assets/MoonHyperDrive-1.20.1-1.0.0.jar");
const FABRIC_API: &[u8] = include_bytes!("../../assets/fabric-api.jar");
const FABRIC_PROFILE_JSON: &str = include_str!("../../assets/fabric-profile.json");
const FABRIC_VERSION_ID: &str = "fabric-loader-0.16.14-1.20.1";
const PROFILE_KEY: &str = "moon-hyperdrive-1.20.1";
const PROFILE_NAME: &str = "Moon HyperDrive 1.20.1";

fn minecraft_dir() -> PathBuf { roaming().join(".minecraft") }

fn install_jars(app: &mut App, mods: &Path) -> Result<(), String> {
    fs::create_dir_all(mods).map_err(|e| e.to_string())?;
    app.step("Instalando Moon HyperDrive (Lykan, Chiron, Revuelto…)…", 35);
    fs::write(mods.join("MoonHyperDrive-1.20.1-1.0.0.jar"), MOD_JAR).map_err(|e| e.to_string())?;
    let has_api = fs::read_dir(mods).map(|rd| rd.flatten().any(|e| {
        let n = e.file_name().to_string_lossy().to_lowercase();
        n.starts_with("fabric-api") && n.ends_with(".jar")
    })).unwrap_or(false);
    if !has_api {
        app.step("Instalando Fabric API (lo necesita el mod)…", 55);
        fs::write(mods.join("fabric-api-0.92.13+1.20.1.jar"), FABRIC_API).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn install_fabric_version(app: &mut App) -> Result<(), String> {
    let dir = minecraft_dir().join("versions").join(FABRIC_VERSION_ID);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = dir.join(format!("{FABRIC_VERSION_ID}.json"));
    if !json.exists() {
        app.step("Preparando Fabric 1.20.1 (el launcher descargará sus librerías)…", 70);
        fs::write(&json, FABRIC_PROFILE_JSON).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn create_official_profile(app: &mut App) -> Result<bool, String> {
    let mc = minecraft_dir();
    fs::create_dir_all(&mc).map_err(|e| e.to_string())?;
    let file = mc.join("launcher_profiles.json");
    let now = now_iso();
    let profile = format!(
        "\"{PROFILE_KEY}\":{{\"name\":\"{PROFILE_NAME}\",\"type\":\"custom\",\"created\":\"{now}\",\"lastUsed\":\"{now}\",\"lastVersionId\":\"{FABRIC_VERSION_ID}\"}}"
    );
    if !file.exists() {
        app.step("Creando tu perfil de Minecraft…", 85);
        fs::write(&file, format!("{{\"profiles\":{{{profile}}},\"settings\":{{}},\"version\":3}}")).map_err(|e| e.to_string())?;
        return Ok(true);
    }
    let content = fs::read_to_string(&file).map_err(|e| e.to_string())?;
    if content.contains(&format!("\"{PROFILE_KEY}\"")) { return Ok(false); }
    app.step("Creando tu perfil de Minecraft…", 85);
    let _ = fs::copy(&file, mc.join("launcher_profiles.json.bak-moon"));
    let updated = insert_profile(&content, &profile)
        .ok_or("No pude leer launcher_profiles.json. Abre Minecraft una vez y reinténtalo.")?;
    fs::write(&file, updated).map_err(|e| e.to_string())?;
    Ok(true)
}

fn insert_profile(content: &str, profile: &str) -> Option<String> {
    let pos = content.find("\"profiles\"")?;
    let brace = content[pos..].find('{')? + pos;
    let rest = &content[brace + 1..];
    let next = rest.chars().find(|c| !c.is_whitespace())?;
    if next == '}' {
        Some(format!("{}{}{}", &content[..=brace], profile, rest))
    } else {
        Some(format!("{}{},{}", &content[..=brace], profile, rest))
    }
}

fn create_prism_instance(app: &mut App, instances: &Path) -> Result<PathBuf, String> {
    let inst = instances.join("Moon HyperDrive 1.20.1");
    let mods = inst.join(".minecraft").join("mods");
    fs::create_dir_all(&mods).map_err(|e| e.to_string())?;
    app.step("Creando la instancia en tu launcher…", 25);
    let cfg = "[General]\nConfigVersion=1.2\nInstanceType=OneSix\nname=Moon HyperDrive 1.20.1\niconKey=default\n";
    fs::write(inst.join("instance.cfg"), cfg).map_err(|e| e.to_string())?;
    let pack = "{\"components\":[{\"cachedName\":\"Minecraft\",\"cachedVersion\":\"1.20.1\",\"important\":true,\"uid\":\"net.minecraft\",\"version\":\"1.20.1\"},{\"cachedName\":\"Fabric Loader\",\"cachedVersion\":\"0.16.14\",\"uid\":\"net.fabricmc.fabric-loader\",\"version\":\"0.16.14\"}],\"formatVersion\":1}";
    fs::write(inst.join("mmc-pack.json"), pack).map_err(|e| e.to_string())?;
    install_jars(app, &mods)?;
    Ok(inst)
}

// ---------- Detección de launchers/clientes instalados ----------
struct Target { label: String, data: String }

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default();
    v.sort();
    v
}

fn official_profile_names() -> Vec<String> {
    let file = minecraft_dir().join("launcher_profiles.json");
    let content = fs::read_to_string(file).unwrap_or_default();
    let mut names = Vec::new();
    let mut rest = content.as_str();
    while let Some(pos) = rest.find("\"name\"") {
        rest = &rest[pos + 6..];
        if let Some(q1) = rest.find('"') {
            // saltar ':' y espacios hasta la comilla del valor
            let after = &rest[q1 + 1..];
            if let Some(q2) = after.find('"') {
                let name = &after[..q2];
                if !name.is_empty() && name.len() < 60 && !names.contains(&name.to_string()) {
                    names.push(name.to_string());
                }
                rest = &after[q2 + 1..];
                continue;
            }
        }
        break;
    }
    names
}

fn detect_targets() -> Vec<Target> {
    let mut out: Vec<Target> = Vec::new();
    out.push(Target {
        label: "Crear perfil nuevo «Moon HyperDrive 1.20.1» — launcher oficial".into(),
        data: "create-official".into(),
    });
    // Perfiles ya creados en el launcher oficial (mods compartidos en .minecraft)
    for name in official_profile_names().into_iter().take(2) {
        out.push(Target {
            label: format!("Perfil «{name}» ya creado — launcher oficial"),
            data: format!("mods|{}", minecraft_dir().join("mods").display()),
        });
    }
    // Instancias de launchers conocidos, solo si están instalados en el PC
    let known: Vec<(&str, PathBuf, &str)> = vec![
        ("Prism Launcher", roaming().join("PrismLauncher").join("instances"), ".minecraft\\mods"),
        ("MultiMC", roaming().join("MultiMC").join("instances"), ".minecraft\\mods"),
        ("ATLauncher", roaming().join("ATLauncher").join("instances"), "mods"),
        ("CurseForge", user_home().join("curseforge").join("minecraft").join("Instances"), "mods"),
        ("Modrinth App", roaming().join("ModrinthApp").join("profiles"), "mods"),
    ];
    let mut prism_instances: Option<PathBuf> = None;
    for (launcher, instances, mods_rel) in &known {
        if !instances.is_dir() { continue; }
        if *launcher == "Prism Launcher" || *launcher == "MultiMC" {
            if prism_instances.is_none() { prism_instances = Some(instances.clone()); }
        }
        for inst in subdirs(instances).into_iter().take(2) {
            let name = inst.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if name.starts_with('.') { continue; }
            let mods = inst.join(mods_rel.replace('\\', "/"));
            out.push(Target {
                label: format!("Instancia «{name}» — {launcher}"),
                data: format!("mods|{}", mods.display()),
            });
            if out.len() >= 6 { break; }
        }
        if out.len() >= 6 { break; }
    }
    if let Some(instances) = prism_instances {
        out.push(Target {
            label: "Crear instancia nueva «Moon HyperDrive 1.20.1» — Prism/MultiMC".into(),
            data: format!("create-prism|{}", instances.display()),
        });
    }
    out.push(Target {
        label: "Elegir otra carpeta de mods… (cualquier launcher/cliente)".into(),
        data: "manual".into(),
    });
    out.truncate(8);
    out
}

fn refresh_info(app: &mut App) {
    let data = app.option_data.get(app.selected).cloned().unwrap_or_default();
    app.info_line = if let Some(path) = data.strip_prefix("mods|") {
        format!("El mod irá a: {path}")
    } else if data == "create-official" {
        format!("Se creará el perfil en {} y el mod irá a su carpeta mods.", minecraft_dir().display())
    } else if let Some(path) = data.strip_prefix("create-prism|") {
        format!("Se creará la instancia en: {path}")
    } else {
        "Pulsa «Instalar el mod» y elige la carpeta mods de tu launcher.".into()
    };
}

fn install(app: &mut App, hwnd: Hwnd) {
    let data = app.option_data.get(app.selected).cloned().unwrap_or_default();
    // Carpeta manual: pedirla antes de empezar.
    let data = if data == "manual" {
        match pick_folder(hwnd, "Elige la carpeta de tu perfil/instancia (o su carpeta mods)") {
            Some(picked) => {
                let mods = if picked.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case("mods")).unwrap_or(false) {
                    picked
                } else { picked.join("mods") };
                format!("mods|{}", mods.display())
            }
            None => { app.status = "Instalación cancelada: no elegiste carpeta.".into(); return; }
        }
    } else { data };
    app.busy = true;
    let result = (|| -> Result<String, String> {
        app.step("Preparando la instalación…", 10);
        if data == "create-official" {
            install_jars(app, &minecraft_dir().join("mods"))?;
            install_fabric_version(app)?;
            let created = create_official_profile(app)?;
            Ok(if created {
                "¡Listo! Abre Minecraft y elige el perfil «Moon HyperDrive 1.20.1».".into()
            } else {
                "¡Listo! Tu perfil «Moon HyperDrive 1.20.1» ya estaba creado.".into()
            })
        } else if let Some(path) = data.strip_prefix("create-prism|") {
            let inst = create_prism_instance(app, Path::new(path))?;
            Ok(format!("¡Listo! Instancia creada en {}. Abre tu launcher y juega.", inst.display()))
        } else if let Some(path) = data.strip_prefix("mods|") {
            install_jars(app, Path::new(path))?;
            Ok(format!("¡Listo! Mod instalado en {path}. Abre ese perfil con Fabric 1.20.1 y a conducir."))
        } else {
            Err("Opción no reconocida.".into())
        }
    })();
    match result { Ok(m) => app.done(&m), Err(e) => app.fail(&format!("Algo falló: {e}")) }
}

fn on_click(app: &mut App, id: usize, hwnd: Hwnd) {
    match id {
        1 => install(app, hwnd),
        2 => {
            // Abrir la carpeta mods del destino elegido (o la oficial).
            let data = app.option_data.get(app.selected).cloned().unwrap_or_default();
            let dir = if let Some(path) = data.strip_prefix("mods|") {
                PathBuf::from(path)
            } else { minecraft_dir().join("mods") };
            let _ = fs::create_dir_all(&dir);
            open_path(&dir);
        }
        3 => open_url("https://discord.gg/N5BPNCdPkS"),
        1000..=1007 => refresh_info(app),
        _ => {}
    }
}

fn main() {
    let targets = detect_targets();
    let n = targets.len();
    let mut app = App::new(
        "Moon HyperDrive",
        "El mod de coches de SoyHckrcitoo para Minecraft Fabric 1.20.1.\nElige tu perfil o launcher y a conducir: sin administrador.",
        vec![
            "Lykan Hypersport, Chiron, Revuelto, Jesko y Nevera conducibles".into(),
            "Garaje con tuning: pinta, repara y mejora el motor".into(),
            "Daño real: choques, humo, fuego… y en agua se ahoga".into(),
            "MoonLight (tecla L): luz tipo shader sin perder FPS".into(),
        ],
        Theme { bg_top: (0, 0, 0), bg_bottom: (0, 0, 0), accent_a: (139, 47, 247), accent_b: (232, 47, 160), card: (18, 12, 34), variant: 0 },
        "SoyHckrcitoo  •  Fabric 1.20.1  •  No necesitas ser administrador",
        on_click,
    );
    app.selector_label = "¿Dónde lo instalo? (detectado en tu PC)".into();
    app.options_top = 348;
    app.options = targets.iter().map(|t| t.label.clone()).collect();
    app.option_data = targets.iter().map(|t| t.data.clone()).collect();
    refresh_info(&mut app);
    let buttons_y = 348 + n as i32 * 42 + 34;
    app.add_button(1, "Instalar el mod", BtnKind::Primary, 48, buttons_y, 684, 56);
    app.add_button(2, "Abrir carpeta de mods del destino", BtnKind::Secondary, 48, buttons_y + 68, 684, 46);
    app.add_button(3, "Únete a mi Discord", BtnKind::Ghost, 262, buttons_y + 122, 256, 34);
    app.status = "Elige destino y pulsa «Instalar el mod».".into();
    run(app, "Moon HyperDrive — Instalador", 780, buttons_y + 260);
}
