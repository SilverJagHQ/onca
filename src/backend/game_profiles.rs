use super::rtx_config::HardwareProfile;
use gtk::glib;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

pub fn profiles_path() -> PathBuf {
    glib::user_config_dir().join("onca").join("profiles.toml")
}

pub fn load() -> BTreeMap<u64, HardwareProfile> {
    let mut map = BTreeMap::new();
    if let Ok(text) = fs::read_to_string(profiles_path()) {
        parse_toml(&mut map, &text);
    }
    map
}

pub fn save(profiles: &BTreeMap<u64, HardwareProfile>) -> anyhow::Result<()> {
    let path = profiles_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, format_toml(profiles))?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn get(place_id: u64) -> Option<HardwareProfile> {
    load().get(&place_id).copied()
}

pub fn set(place_id: u64, profile: Option<HardwareProfile>) -> anyhow::Result<()> {
    let mut map = load();
    match profile {
        Some(p) => {
            map.insert(place_id, p);
        }
        None => {
            map.remove(&place_id);
        }
    }
    save(&map)
}

pub fn format_toml(profiles: &BTreeMap<u64, HardwareProfile>) -> String {
    let mut out = String::new();
    for (&place_id, &profile) in profiles {
        out.push_str(&format!("{place_id} = \"{}\"\n", profile.id()));
    }
    out
}

pub fn parse_toml(out: &mut BTreeMap<u64, HardwareProfile>, text: &str) {
    for raw_line in text.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().trim_matches('"');
        let val = val.trim().trim_matches('"');
        if let (Ok(place_id), Some(profile)) = (key.parse::<u64>(), HardwareProfile::parse(val)) {
            out.insert(place_id, profile);
        }
    }
}

pub fn extract_place_id(uri: &str) -> Option<u64> {
    let lower = uri.to_ascii_lowercase();
    for needle in ["placeid=", "placeid%3d"] {
        if let Some(pos) = lower.find(needle) {
            let rest = &uri[pos + needle.len()..];
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(id) = digits.parse::<u64>()
                && id > 0
            {
                return Some(id);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_per_game_profiles_toml() {
        let mut profiles = BTreeMap::new();
        profiles.insert(17625359962, HardwareProfile::CompetitiveLowLatency);
        profiles.insert(3351674303, HardwareProfile::CinemaSsaa);
        profiles.insert(142823291, HardwareProfile::FsrQuality);

        let encoded = format_toml(&profiles);
        let mut decoded = BTreeMap::new();
        parse_toml(&mut decoded, &encoded);
        assert_eq!(decoded, profiles);
    }

    #[test]
    fn extracts_place_id_from_plain_and_encoded_launch_uris() {
        assert_eq!(
            extract_place_id("roblox://experiences/start?placeId=17625359962&gameInstanceId=abc"),
            Some(17625359962)
        );
        assert_eq!(
            extract_place_id(
                "roblox-player:1+launchmode:play+placelauncherurl:https%3A%2F%2Fassetgame.roblox.com%2Fgame%2FPlaceLauncher.ashx%3Frequest%3DRequestGame%26placeId%3D3351674303%26isPlayTogetherGame%3Dfalse"
            ),
            Some(3351674303)
        );
        assert_eq!(extract_place_id("roblox://home"), None);
    }
}
