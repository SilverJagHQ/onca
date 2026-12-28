mod document;

use super::prefix;
use crate::state::{AppState, RobloxSetting, RobloxSettings, SettingKind, SettingValue};
use anyhow::{Context, bail};
use document::Property;
use gtk::glib;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const USERS_INSIDE_PREFIX: &str = "root/Users";
const ROBLOX_INSIDE_USER: &str = "Library/Roblox";
const FILE_NAME_START: &str = "GlobalBasicSettings_";
const FILE_NAME_END: &str = ".xml";
const DEFAULT_SETTINGS_FILE: &str = "GlobalBasicSettings_13.xml";
const UNFINISHED_EXTENSION: &str = "xml.partial";
const UNCAPPED_ROBLOX_FPS: i64 = 240;
const MANUAL_MAX_SAVED_QUALITY: i64 = 10;
const MANUAL_MAX_ENGINE_QUALITY: i64 = 21;
const QUALITY_OPTIMIZATION_MODE: i64 = 2;

const MINIMAL_SETTINGS_XML: &str = "<roblox xmlns:xmime=\"http://www.w3.org/2005/05/xmlmime\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xsi:noNamespaceSchemaLocation=\"http://www.roblox.com/roblox.xsd\" version=\"4\">\n\
\t<External>null</External>\n\
\t<External>nil</External>\n\
\t<Item class=\"UserGameSettings\" referent=\"RBX00000000000000000000000000000000\">\n\
\t\t<Properties>\n\
\t\t</Properties>\n\
\t</Item>\n\
</roblox>\n";

pub fn refresh(state: &AppState) {
    let settings = prefix::location_of(&state.prefix())
        .and_then(|prefix_directory| settings_file(&prefix_directory))
        .map_or(RobloxSettings::NotCreated, |file| load(&file));
    if state.roblox_settings() != settings {
        state.set_roblox_settings(settings);
    }
}

pub fn change(state: &AppState, setting: RobloxSetting, value: SettingValue) {
    let changed = try_change(state, setting, value);
    refresh(state);
    if let Err(error) = changed {
        state.notify_roblox_settings();
        state.report_error(&format!("{error:#}"));
    }
}

pub fn sync_for_launch(
    prefix_directory: &Path,
    fps_limit: u32,
    force_max_graphics: bool,
) -> anyhow::Result<()> {
    let target_fps = if fps_limit > 0 {
        i64::from(fps_limit)
    } else {
        UNCAPPED_ROBLOX_FPS
    };
    let mut updates = vec![(
        RobloxSetting::integer("FramerateCap"),
        SettingValue::Integer(target_fps),
    )];
    if force_max_graphics {
        updates.push((
            RobloxSetting::token("SavedQualityLevel"),
            SettingValue::Integer(MANUAL_MAX_SAVED_QUALITY),
        ));
        updates.push((
            RobloxSetting::integer("GraphicsQualityLevel"),
            SettingValue::Integer(MANUAL_MAX_ENGINE_QUALITY),
        ));
        updates.push((
            RobloxSetting::token("GraphicsOptimizationMode"),
            SettingValue::Integer(QUALITY_OPTIMIZATION_MODE),
        ));
    }

    if let Some(existing_file) = settings_file(prefix_directory) {
        let xml = fs::read_to_string(&existing_file)
            .with_context(|| format!("Couldn't read {}", existing_file.display()))?;
        let changed = apply_launch_updates(&xml, &updates)?;
        if changed != xml {
            replace_contents(&existing_file, &changed)
                .with_context(|| format!("Couldn't write {}", existing_file.display()))?;
        }
        return Ok(());
    }

    let target_file = default_settings_file_path(prefix_directory);
    if let Some(parent) = target_file.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Couldn't create {}", parent.display()))?;
    }
    let contents = apply_launch_updates(MINIMAL_SETTINGS_XML, &updates)?;
    write_new_contents(&target_file, &contents)
        .with_context(|| format!("Couldn't create {}", target_file.display()))
}

fn try_change(state: &AppState, setting: RobloxSetting, value: SettingValue) -> anyhow::Result<()> {
    if state.running() {
        bail!("Close Roblox before changing its settings, or it would overwrite them.");
    }
    let file = prefix::location_of(&state.prefix())
        .and_then(|prefix_directory| settings_file(&prefix_directory))
        .context("Roblox hasn't created its settings file in this prefix yet.")?;
    save(&file, setting, value)
        .with_context(|| format!("Couldn't change Roblox's settings in {}", file.display()))
}

fn settings_file(prefix_directory: &Path) -> Option<PathBuf> {
    fs::read_dir(prefix_directory.join(USERS_INSIDE_PREFIX))
        .into_iter()
        .flatten()
        .flatten()
        .flat_map(|user| {
            fs::read_dir(user.path().join(ROBLOX_INSIDE_USER))
                .into_iter()
                .flatten()
                .flatten()
        })
        .filter_map(|entry| {
            let version = file_version(entry.file_name().to_str()?)?;
            let metadata = fs::metadata(entry.path()).ok()?;
            let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            metadata
                .is_file()
                .then(|| ((version, modified), entry.path()))
        })
        .max()
        .map(|(_, file)| file)
}

fn default_settings_file_path(prefix_directory: &Path) -> PathBuf {
    let users_dir = prefix_directory.join(USERS_INSIDE_PREFIX);
    let existing_user = fs::read_dir(&users_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .find(|name| !name.starts_with('.') && name != "Shared");
    let user_name = existing_user.unwrap_or_else(|| {
        let raw = glib::user_name();
        let candidate = raw.to_string_lossy();
        if candidate.is_empty() || candidate.contains('/') {
            "user".to_owned()
        } else {
            candidate.into_owned()
        }
    });
    users_dir
        .join(user_name)
        .join(ROBLOX_INSIDE_USER)
        .join(DEFAULT_SETTINGS_FILE)
}

fn file_version(file_name: &str) -> Option<u32> {
    file_name
        .strip_prefix(FILE_NAME_START)?
        .strip_suffix(FILE_NAME_END)?
        .parse()
        .ok()
}

fn load(file: &Path) -> RobloxSettings {
    match fs::read_to_string(file) {
        Ok(xml) => match values_in(&xml) {
            Ok(values) => RobloxSettings::Found(values),
            Err(error) => RobloxSettings::Unreadable(format!("{error:#}")),
        },
        Err(error) if error.kind() == ErrorKind::NotFound => RobloxSettings::NotCreated,
        Err(error) => RobloxSettings::Unreadable(error.to_string()),
    }
}

fn save(file: &Path, setting: RobloxSetting, value: SettingValue) -> anyhow::Result<()> {
    let xml = fs::read_to_string(file)?;
    let changed = with_value(&xml, setting, value)?;
    if changed != xml {
        replace_contents(file, &changed)?;
    }
    Ok(())
}

fn apply_launch_updates(
    xml: &str,
    updates: &[(RobloxSetting, SettingValue)],
) -> anyhow::Result<String> {
    let mut current = xml.to_owned();
    for &(setting, value) in updates {
        current = with_or_insert_value(&current, setting, value)?;
    }
    Ok(current)
}

fn values_in(xml: &str) -> anyhow::Result<BTreeMap<(String, SettingKind), SettingValue>> {
    Ok(document::settings_properties(xml)?
        .into_iter()
        .filter_map(|property| {
            let kind = kind_of(&property)?;
            let value = parse_value(kind, &xml[property.value])?;
            Some(((property.name.to_owned(), kind), value))
        })
        .collect())
}

fn with_value(xml: &str, setting: RobloxSetting, value: SettingValue) -> anyhow::Result<String> {
    let name = setting.name;
    let property = document::settings_properties(xml)?
        .into_iter()
        .find(|property| property.name == name && kind_of(property) == Some(setting.kind))
        .with_context(|| format!("The file has no {name} setting."))?;
    let text = value_text(setting.kind, value)
        .with_context(|| format!("{value:?} isn't a valid value for {name}."))?;

    let mut changed = xml.to_owned();
    changed.replace_range(property.value, &text);
    Ok(changed)
}

fn with_or_insert_value(
    xml: &str,
    setting: RobloxSetting,
    value: SettingValue,
) -> anyhow::Result<String> {
    let name = setting.name;
    let text = value_text(setting.kind, value)
        .with_context(|| format!("{value:?} isn't a valid value for {name}."))?;
    if let Some(property) = document::settings_properties(xml)?
        .into_iter()
        .find(|property| property.name == name && kind_of(property) == Some(setting.kind))
    {
        let mut changed = xml.to_owned();
        changed.replace_range(property.value, &text);
        return Ok(changed);
    }

    let tag = xml_tag(setting.kind)
        .with_context(|| format!("{name} cannot be inserted as a scalar XML element."))?;
    let close_offset = document::properties_close_offset(xml)?;
    let prefix = &xml[..close_offset];
    let (insert_at, entry) = match prefix.rfind('\n') {
        Some(nl) if prefix[nl + 1..].chars().all(|c| c == '\t' || c == ' ') => {
            let close_indent = &prefix[nl + 1..];
            let child_indent = if close_indent.contains('\t') {
                format!("{close_indent}\t")
            } else {
                format!("{close_indent}  ")
            };
            (
                nl + 1,
                format!("{child_indent}<{tag} name=\"{name}\">{text}</{tag}>\n"),
            )
        }
        _ => (
            close_offset,
            format!("<{tag} name=\"{name}\">{text}</{tag}>"),
        ),
    };

    let mut changed = String::with_capacity(xml.len() + entry.len());
    changed.push_str(&xml[..insert_at]);
    changed.push_str(&entry);
    changed.push_str(&xml[insert_at..]);
    Ok(changed)
}

fn xml_tag(kind: SettingKind) -> Option<&'static str> {
    match kind {
        SettingKind::Toggle => Some("bool"),
        SettingKind::Integer => Some("int"),
        SettingKind::Token => Some("token"),
        SettingKind::Decimal => Some("float"),
        SettingKind::VectorX | SettingKind::VectorY => None,
    }
}

fn kind_of(property: &Property) -> Option<SettingKind> {
    match (property.kind, property.component) {
        ("bool", None) => Some(SettingKind::Toggle),
        ("int", None) => Some(SettingKind::Integer),
        ("token", None) => Some(SettingKind::Token),
        ("float", None) => Some(SettingKind::Decimal),
        ("Vector2", Some("X")) => Some(SettingKind::VectorX),
        ("Vector2", Some("Y")) => Some(SettingKind::VectorY),
        _ => None,
    }
}

fn parse_value(kind: SettingKind, text: &str) -> Option<SettingValue> {
    let text = text.trim();
    match kind {
        SettingKind::Toggle => text.parse().ok().map(SettingValue::Toggle),
        SettingKind::Integer | SettingKind::Token => text.parse().ok().map(SettingValue::Integer),
        SettingKind::Decimal | SettingKind::VectorX | SettingKind::VectorY => text
            .parse()
            .ok()
            .filter(|number: &f64| number.is_finite())
            .map(SettingValue::Decimal),
    }
}

fn value_text(kind: SettingKind, value: SettingValue) -> Option<String> {
    match (kind, value) {
        (SettingKind::Toggle, SettingValue::Toggle(toggle)) => Some(toggle.to_string()),
        (SettingKind::Integer | SettingKind::Token, SettingValue::Integer(number)) => {
            Some(number.to_string())
        }
        (
            SettingKind::Decimal | SettingKind::VectorX | SettingKind::VectorY,
            SettingValue::Decimal(number),
        ) if number.is_finite() => Some((number as f32).to_string()),
        _ => None,
    }
}

fn replace_contents(file: &Path, contents: &str) -> std::io::Result<()> {
    let target = file.canonicalize()?;
    let unfinished = target.with_extension(UNFINISHED_EXTENSION);
    let written = write_synced(&unfinished, contents, fs::metadata(&target)?.permissions())
        .and_then(|()| fs::rename(&unfinished, &target));
    if written.is_err() {
        let _ = fs::remove_file(&unfinished);
    }
    written
}

fn write_new_contents(file: &Path, contents: &str) -> std::io::Result<()> {
    let unfinished = file.with_extension(UNFINISHED_EXTENSION);
    let written = (|| -> std::io::Result<()> {
        let mut handle = File::create(&unfinished)?;
        handle.write_all(contents.as_bytes())?;
        handle.sync_all()?;
        fs::rename(&unfinished, file)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&unfinished);
    }
    written
}

fn write_synced(path: &Path, contents: &str, permissions: fs::Permissions) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    file.set_permissions(permissions)?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const FIXTURE: &str = r#"<roblox version="4">
	<External>null</External>
	<Item class="UserGameSettings" referent="MADEUP">
		<Properties>
			<bool name="Fullscreen">false</bool>
			<int name="FramerateCap">75</int>
			<token name="SavedQualityLevel">3</token>
			<float name="MasterVolume">0.300000012</float>
			<float name="MouseSensitivity">INF</float>
			<string name="ReducedMotion">not a bool</string>
			<Vector2 name="MouseSensitivityFirstPerson">
				<X>1</X>
				<Y>2</Y>
			</Vector2>
			<string name="Unmanaged">a &lt;b&gt; &amp; c</string>
		</Properties>
	</Item>
	<SharedStrings></SharedStrings>
</roblox>
"#;

    struct TemporaryPrefix(PathBuf);

    impl TemporaryPrefix {
        fn new(name: &str) -> Self {
            let directory = std::env::temp_dir().join(format!(
                "quadra-roblox-settings-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&directory);
            Self(directory)
        }

        fn add(&self, user: &str, file_name: &str) -> PathBuf {
            let roblox = self
                .0
                .join(USERS_INSIDE_PREFIX)
                .join(user)
                .join(ROBLOX_INSIDE_USER);
            fs::create_dir_all(&roblox).unwrap();
            let file = roblox.join(file_name);
            fs::write(&file, FIXTURE).unwrap();
            file
        }
    }

    impl Drop for TemporaryPrefix {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const FULLSCREEN: RobloxSetting = RobloxSetting::toggle("Fullscreen");
    const FRAME_RATE: RobloxSetting = RobloxSetting::integer("FramerateCap");
    const VOLUME: RobloxSetting = RobloxSetting::decimal("MasterVolume");

    #[test]
    fn reads_the_settings_with_the_types_the_file_gives_them() {
        let settings = RobloxSettings::Found(values_in(FIXTURE).unwrap());

        for (setting, value) in [
            (FULLSCREEN, SettingValue::Toggle(false)),
            (FRAME_RATE, SettingValue::Integer(75)),
            (
                RobloxSetting::token("SavedQualityLevel"),
                SettingValue::Integer(3),
            ),
            (VOLUME, SettingValue::Decimal(0.300000012)),
            (
                RobloxSetting::vector_y("MouseSensitivityFirstPerson"),
                SettingValue::Decimal(2.0),
            ),
        ] {
            assert_eq!(settings.get(setting), Some(value), "{setting:?}");
        }
        for absent in [
            RobloxSetting::decimal("MouseSensitivity"),
            RobloxSetting::integer("SavedQualityLevel"),
            RobloxSetting::toggle("ReducedMotion"),
        ] {
            assert_eq!(settings.get(absent), None, "{absent:?}");
        }
    }

    #[test]
    fn changes_only_the_chosen_value() {
        let changed = with_value(FIXTURE, VOLUME, SettingValue::Decimal(0.7)).unwrap();

        assert_eq!(changed, FIXTURE.replace(">0.300000012<", ">0.7<"));
    }

    #[test]
    fn changes_one_component_of_a_vector() {
        let changed = with_value(
            FIXTURE,
            RobloxSetting::vector_y("MouseSensitivityFirstPerson"),
            SettingValue::Decimal(0.5),
        )
        .unwrap();

        assert_eq!(changed, FIXTURE.replace("<Y>2</Y>", "<Y>0.5</Y>"));
    }

    #[test]
    fn refuses_missing_settings_and_mismatched_values() {
        for (setting, value) in [
            (
                RobloxSetting::toggle("CameraYInverted"),
                SettingValue::Toggle(true),
            ),
            (
                RobloxSetting::toggle("ReducedMotion"),
                SettingValue::Toggle(true),
            ),
            (FULLSCREEN, SettingValue::Integer(1)),
            (VOLUME, SettingValue::Decimal(f64::NAN)),
        ] {
            assert!(with_value(FIXTURE, setting, value).is_err(), "{setting:?}");
        }
    }

    #[test]
    fn saves_in_place_and_keeps_the_permissions() {
        let prefix = TemporaryPrefix::new("save");
        let file = prefix.add("someone", "GlobalBasicSettings_13.xml");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();

        save(&file, FRAME_RATE, SettingValue::Integer(144)).unwrap();

        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            FIXTURE.replace(">75<", ">144<")
        );
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn leaves_a_damaged_file_untouched() {
        let prefix = TemporaryPrefix::new("damaged");
        let file = prefix.add("someone", "GlobalBasicSettings_13.xml");
        let damaged = &FIXTURE[..FIXTURE.len() / 2];
        fs::write(&file, damaged).unwrap();

        assert!(matches!(load(&file), RobloxSettings::Unreadable(_)));
        assert!(save(&file, FULLSCREEN, SettingValue::Toggle(true)).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), damaged);
    }

    #[test]
    fn picks_the_newest_version_of_the_players_file() {
        let prefix = TemporaryPrefix::new("versions");
        assert_eq!(settings_file(&prefix.0), None);

        prefix.add("someone", "GlobalBasicSettings_9.xml");
        let newest = prefix.add("someone", "GlobalBasicSettings_13.xml");
        prefix.add("someone", "GlobalBasicSettings_14_Studio.xml");
        prefix.add("another", "GlobalBasicSettings_12.xml");

        assert_eq!(settings_file(&prefix.0), Some(newest));
    }

    #[test]
    fn syncs_fps_and_manual_max_graphics_into_existing_file_preserving_unrelated_entries() {
        let prefix = TemporaryPrefix::new("sync-existing");
        let file = prefix.add("someone", "GlobalBasicSettings_13.xml");

        sync_for_launch(&prefix.0, 160, true).unwrap();

        let written = fs::read_to_string(&file).unwrap();
        assert!(written.contains(r#"<string name="Unmanaged">a &lt;b&gt; &amp; c</string>"#));
        assert!(written.contains("<SharedStrings></SharedStrings>"));

        let parsed = load(&file);
        assert_eq!(parsed.get(FRAME_RATE), Some(SettingValue::Integer(160)));
        assert_eq!(
            parsed.get(RobloxSetting::token("SavedQualityLevel")),
            Some(SettingValue::Integer(10))
        );
        assert_eq!(
            parsed.get(RobloxSetting::integer("GraphicsQualityLevel")),
            Some(SettingValue::Integer(21))
        );
        assert_eq!(
            parsed.get(RobloxSetting::token("GraphicsOptimizationMode")),
            Some(SettingValue::Integer(2))
        );
        assert_eq!(parsed.get(FULLSCREEN), Some(SettingValue::Toggle(false)));
        assert_eq!(
            parsed.get(RobloxSetting::vector_y("MouseSensitivityFirstPerson")),
            Some(SettingValue::Decimal(2.0))
        );
    }

    #[test]
    fn syncs_uncapped_fps_as_240_and_leaves_graphics_alone_when_max_disabled() {
        let prefix = TemporaryPrefix::new("sync-fps-only");
        let file = prefix.add("someone", "GlobalBasicSettings_13.xml");

        sync_for_launch(&prefix.0, 0, false).unwrap();

        let parsed = load(&file);
        assert_eq!(parsed.get(FRAME_RATE), Some(SettingValue::Integer(240)));
        assert_eq!(
            parsed.get(RobloxSetting::token("SavedQualityLevel")),
            Some(SettingValue::Integer(3))
        );
        assert_eq!(
            parsed.get(RobloxSetting::integer("GraphicsQualityLevel")),
            None
        );
    }

    #[test]
    fn creates_minimal_settings_file_in_brand_new_prefix() {
        let prefix = TemporaryPrefix::new("sync-new");
        fs::create_dir_all(prefix.0.join(USERS_INSIDE_PREFIX).join("player")).unwrap();

        sync_for_launch(&prefix.0, 165, true).unwrap();

        let created = settings_file(&prefix.0).expect("settings file should be created");
        assert!(created.ends_with("root/Users/player/Library/Roblox/GlobalBasicSettings_13.xml"));
        let parsed = load(&created);
        assert_eq!(parsed.get(FRAME_RATE), Some(SettingValue::Integer(165)));
        assert_eq!(
            parsed.get(RobloxSetting::token("SavedQualityLevel")),
            Some(SettingValue::Integer(10))
        );
        assert_eq!(
            parsed.get(RobloxSetting::integer("GraphicsQualityLevel")),
            Some(SettingValue::Integer(21))
        );
        assert_eq!(
            parsed.get(RobloxSetting::token("GraphicsOptimizationMode")),
            Some(SettingValue::Integer(2))
        );
    }
}
