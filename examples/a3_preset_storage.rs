use a3_preset_parser::Preset;
use anyhow::{Error, Context};
use fs_err as fs;
use humansize::{ISizeFormatter, BINARY};
use serde::{Deserialize, Serialize};
use serde::de::DeserializeOwned;

use std::env::args_os;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::fmt;

#[derive(Debug, Clone, Copy)]
struct PresetStorage<'p> {
  preset: &'p Preset,
  preset_name: &'p str,
  steam_mods_storage: &'p HashMap<u64, u64>
}

impl<'p> fmt::Display for PresetStorage<'p> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let mut steam_mods_total_storage_size = 0;
    let mut steam_mods = Vec::new();
    for steam_mod in self.preset.steam_mods.iter() {
      let steam_mod_storage_size = self.steam_mods_storage.get(&steam_mod.id).copied();
      steam_mods.push((steam_mod, steam_mod_storage_size));
      if let Some(steam_mod_storage_size) = steam_mod_storage_size {
        steam_mods_total_storage_size += steam_mod_storage_size;
      };
    };

    steam_mods.sort_by_key(|&(_, storage_size)| std::cmp::Reverse(storage_size));

    writeln!(f, "Storage breakdown for preset {}:", self.preset_name)?;
    writeln!(f, "Total Size: {}", ISizeFormatter::new(steam_mods_total_storage_size, BINARY))?;
    for (steam_mod, steam_mod_storage_size) in steam_mods {
      if let Some(steam_mod_storage_size) = steam_mod_storage_size {
        writeln!(f, "- ({}) {steam_mod}", ISizeFormatter::new(steam_mod_storage_size, BINARY))?;
      } else {
        writeln!(f, "- (unknown size) {steam_mod}")?;
      };
    };

    Ok(())
  }
}

fn main() {
  if let Err(err) = run() {
    eprintln!("{err}");
  };

  use std::io::prelude::*;
  let _ = std::io::stdin().lock().read(&mut []);
}

fn run() -> Result<(), Error> {
  let arma_launcher_path = dirs::data_local_dir()
    .context("could not locate user's local data directory")?;

  //let arma_launcher_local_path = arma_launcher_path.join("Arma 3 Launcher/Local.json");
  //let arma_launcher_local = read_json::<ModsLocal>(&arma_launcher_local_path)?;

  let arma_launcher_steam_path = arma_launcher_path.join("Arma 3 Launcher/Steam.json");
  let arma_launcher_steam = read_json::<ModsSteam>(&arma_launcher_steam_path)?;

  let steam_mods_storage = arma_launcher_steam.extensions.iter()
    .map(|extension| (extension.storage_info.published_id, extension.storage_info.file_system_size))
    .collect::<HashMap<u64, u64>>();

  for path in args_os().skip(1).map(PathBuf::from) {
    let document_text = fs::read_to_string(&path)
      .with_context(|| format!("failed to read preset file {}", path.display()))?;

    let preset = document_text.parse::<Preset>()
      .with_context(|| format!("failed to parse preset file {}", path.display()))?;

    let preset_name = preset.preset_name.as_deref()
      .or_else(|| path.file_stem().and_then(std::ffi::OsStr::to_str))
      .unwrap_or("Preset").to_owned();

    println!("{}", PresetStorage {
      preset: &preset,
      preset_name: &preset_name,
      steam_mods_storage: &steam_mods_storage
    });
  };

  Ok(())
}

fn read_json<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<T, Error> {
  let path = path.as_ref();
  let file = fs::File::open(path)
    .with_context(|| format!("failed to read json file: {}", path.display()))?;
  let value = serde_json::from_reader(file)
    .with_context(|| format!("failed to parse json file: {}", path.display()))?;
  Ok(value)
}

#[derive(Debug, Deserialize, Serialize)]
struct ModsLocal {
  #[serde(rename = "autodetectionDirectories")]
  autodetection_directories: Vec<PathBuf>,
  #[serde(rename = "knownLocalMods")]
  known_local_mods: Vec<PathBuf>,
  #[serde(rename = "userDirectories")]
  user_directories: Vec<PathBuf>
}

#[derive(Debug, Deserialize, Serialize)]
struct ModsSteam {
  #[serde(rename = "Extensions")]
  extensions: Vec<ModSteam>,
  #[serde(rename = "MarkAsLoadedAfterDownload")]
  mark_as_loaded_after_download: Vec<String>
}

#[derive(Debug, Deserialize, Serialize)]
struct ModSteam {
  #[serde(rename = "Id")]
  id: String,
  #[serde(rename = "DisplayName")]
  display_name: String,
  #[serde(rename = "Author")]
  author: String,
  #[serde(rename = "CanBeAutoupdated")]
  can_be_autoupdated: bool,
  #[serde(rename = "CanBeRemoved")]
  can_be_removed: bool,
  #[serde(rename = "CanBeRepaired")]
  can_be_repaired: bool,
  #[serde(rename = "ExtensionPath")]
  extension_path: PathBuf,
  #[serde(rename = "ExtensionType")]
  extension_type: u64,
  #[serde(rename = "FileSystemSpaceRequired")]
  file_system_space_required: u64,
  #[serde(rename = "IsAutomaticUpdateEnabled")]
  is_automatic_update_enabled: bool,
  #[serde(rename = "IsExpanded")]
  is_expanded: bool,
  #[serde(rename = "IsFileSystemObjectRequired")]
  is_file_system_object_required: bool,
  #[serde(rename = "IsUpdateAvailable")]
  is_update_available: bool,
  #[serde(rename = "Url")]
  url: String,
  #[serde(rename = "StorageInfo")]
  storage_info: ModSteamStorageInfo,
  #[serde(rename = "IsInstalled")]
  is_installed: bool,
  #[serde(rename = "SteamDependencies")]
  steam_dependencies: Vec<u64>
}

#[derive(Debug, Deserialize, Serialize)]
struct ModSteamStorageInfo {
  #[serde(rename = "DisplayName")]
  display_name: String,
  #[serde(rename = "FileHandle")]
  file_handle: u64,
  #[serde(rename = "FileSystemSize")]
  file_system_size: u64,
  #[serde(rename = "InSitu")]
  in_situ: bool,
  #[serde(rename = "IsUgcContent")]
  is_ugc_content: bool,
  #[serde(rename = "LastUpdate")]
  last_update: u64,
  #[serde(rename = "ModCustomizationEnabled")]
  mod_customization_enabled: bool,
  #[serde(rename = "OwnerUserId")]
  owner_user_id: u64,
  #[serde(rename = "PreviewImageFileHandle")]
  preview_image_file_handle: u64,
  #[serde(rename = "PublishTimestamp")]
  publish_timestamp: u64,
  #[serde(rename = "PublishedId")]
  published_id: u64
}
