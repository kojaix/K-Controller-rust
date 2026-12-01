use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const MAX_CONTROLLERS: usize = 4;
pub const BUILTIN_PROFILES: &[&str] = &["xbox", "playstation", "switch", "sdl_universal"];

pub type ButtonMap = HashMap<String, String>;
pub type PlayerMappings = HashMap<String, ButtonMap>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_device_profile")]
    pub device_profile: String,
    #[serde(default)]
    pub buttons: ButtonMap,
    #[serde(default)]
    pub player_mappings: PlayerMappings,
}

fn default_device_profile() -> String {
    "sdl_universal".to_string()
}

impl Profile {
    pub fn normalize(&mut self) {
        let mut clean = PlayerMappings::new();
        for i in 1..=MAX_CONTROLLERS {
            let key = format!("Joystick {i}");
            let mapping = self.player_mappings.remove(&key).unwrap_or_default();
            clean.insert(key, mapping);
        }
        self.player_mappings = clean;
    }

    pub fn is_builtin(&self) -> bool {
        BUILTIN_PROFILES.contains(&self.id.as_str())
    }
}

#[derive(Debug, Error)]
pub enum ProfileError {
    #[error("perfil não encontrado: {0}")]
    NotFound(String),
    #[error("perfil embutido não pode ser modificado: {0}")]
    Builtin(String),
    #[error("perfil-base desconhecido: {0}")]
    UnknownBase(String),
    #[error("nome inválido")]
    InvalidName,
    #[error("falha de I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn slugify(name: &str) -> String {
    let lowered = name.to_lowercase().replace(' ', "_");
    let mut out = String::with_capacity(lowered.len());
    for c in lowered.chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

pub struct ProfileManager {
    profiles_dir: PathBuf,
    profiles: HashMap<String, Profile>,
    active: String,
}

impl ProfileManager {
    pub fn new(profiles_dir: impl Into<PathBuf>) -> Self {
        Self {
            profiles_dir: profiles_dir.into(),
            profiles: HashMap::new(),
            active: "xbox".to_string(),
        }
    }

    pub fn profiles_dir(&self) -> &Path { &self.profiles_dir }
    pub fn profiles(&self) -> &HashMap<String, Profile> { &self.profiles }
    pub fn active(&self) -> &str { &self.active }

    pub fn available(&self) -> Vec<&Profile> {
        let mut v: Vec<_> = self.profiles.values().collect();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    }

    pub fn load(&mut self) -> Vec<(PathBuf, ProfileError)> {
        self.profiles.clear();
        let mut errors = Vec::new();

        // Registra os quatro perfis embutidos.
        for id in BUILTIN_PROFILES {
            let profile = Profile {
                id: id.to_string(),
                name: match *id {
                    "xbox" => "Xbox",
                    "playstation" => "PlayStation",
                    "switch" => "Nintendo Switch",
                    "sdl_universal" => "SDL Universal",
                    _ => id,
                }
                .to_string(),
                description: match *id {
                    "xbox" => "Layout padrão Xbox",
                    "playstation" => "Layout de símbolos PlayStation",
                    "switch" => "Layout padrão Nintendo Switch",
                    "sdl_universal" => "Perfil universal para jogos e emuladores compatíveis com SDL",
                    _ => "",
                }
                .to_string(),
                device_profile: id.to_string(),
                buttons: match *id {
                    "playstation" => HashMap::from([
                        ("A".to_string(), "CROSS".to_string()),
                        ("B".to_string(), "CIRCLE".to_string()),
                        ("X".to_string(), "SQUARE".to_string()),
                        ("Y".to_string(), "TRIANGLE".to_string()),
                    ]),
                    "switch" => HashMap::from([
                        ("A".to_string(), "B".to_string()),
                        ("B".to_string(), "A".to_string()),
                        ("X".to_string(), "X".to_string()),
                        ("Y".to_string(), "Y".to_string()),
                    ]),
                    _ => HashMap::new(),
                },
                player_mappings: PlayerMappings::new(),
            };

            self.profiles.insert(profile.id.clone(), profile);
        }

        if let Err(e) = std::fs::create_dir_all(&self.profiles_dir) {
            errors.push((self.profiles_dir.clone(), ProfileError::Io(e)));
            return errors;
        }

        let entries = match std::fs::read_dir(&self.profiles_dir) {
            Ok(e) => e,
            Err(e) => {
                errors.push((self.profiles_dir.clone(), ProfileError::Io(e)));
                return errors;
            }
        };

        for entry in entries.flatten() {
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }

            if path.file_stem().and_then(|s| s.to_str()) == Some("custom_mappings") {
                continue;
            }

            match Self::read_profile_file(&path) {
                Ok(mut profile) => {
                    profile.normalize();

                    // Os perfis embutidos são definidos pelo próprio aplicativo.
                    // Não substituímos suas definições pelos arquivos antigos.
                    if profile.is_builtin() {
                        continue;
                    }

                    self.profiles.insert(profile.id.clone(), profile);
                }
                Err(e) => errors.push((path, e)),
            }
        }

        errors
    }

    fn read_profile_file(path: &Path) -> Result<Profile, ProfileError> {
        let text = std::fs::read_to_string(path)?;
        let mut profile: Profile = serde_json::from_str(&text)?;
        if profile.id.is_empty() {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                profile.id = stem.to_string();
            } else {
                return Err(ProfileError::InvalidName);
            }
        }
        Ok(profile)
    }

    fn write_profile_file(&self, profile: &Profile) -> Result<(), ProfileError> {
        let final_path = self.profiles_dir.join(format!("{}.json", profile.id));
        let tmp_path = self.profiles_dir.join(format!(".{}.json.tmp", profile.id));

        let json = serde_json::to_string_pretty(profile)?;
        std::fs::write(&tmp_path, json)?;
        std::fs::rename(&tmp_path, &final_path)?;
        Ok(())
    }

    pub fn set_active(&mut self, id: &str) -> bool {
        if self.profiles.contains_key(id) {
            self.active = id.to_string();
            true
        } else {
            false
        }
    }

    pub fn create(
        &mut self,
        name: &str,
        description: &str,
        player_mappings: Option<PlayerMappings>,
        base_id: &str,
    ) -> Result<String, ProfileError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(ProfileError::InvalidName);
        }

        let base = self
            .profiles
            .get(base_id)
            .ok_or_else(|| ProfileError::UnknownBase(base_id.to_string()))?;

        let mut profile_id = slugify(name);
        if profile_id.is_empty() {
            return Err(ProfileError::InvalidName);
        }

        let original = profile_id.clone();
        let mut counter = 2;
        while self.profiles.contains_key(&profile_id)
            || self.profiles_dir.join(format!("{profile_id}.json")).exists()
        {
            profile_id = format!("{original}_{counter}");
            counter += 1;
        }

        let mut clean = PlayerMappings::new();
        for i in 1..=MAX_CONTROLLERS {
            let key = format!("Joystick {i}");
            let m = player_mappings
                .as_ref()
                .and_then(|pm| pm.get(&key).cloned())
                .unwrap_or_default();
            clean.insert(key, m);
        }

        let profile = Profile {
            id: profile_id.clone(),
            name: name.to_string(),
            description: description.to_string(),
            device_profile: base.device_profile.clone(),
            buttons: base.buttons.clone(),
            player_mappings: clean,
        };

        self.write_profile_file(&profile)?;
        self.profiles.insert(profile_id.clone(), profile);
        Ok(profile_id)
    }

    pub fn edit(&mut self, id: &str, name: &str, description: &str) -> Result<(), ProfileError> {
        if BUILTIN_PROFILES.contains(&id) {
            return Err(ProfileError::Builtin(id.to_string()));
        }
        let profile = self
            .profiles
            .get_mut(id)
            .ok_or_else(|| ProfileError::NotFound(id.to_string()))?;

        let name = name.trim();
        if name.is_empty() {
            return Err(ProfileError::InvalidName);
        }
        profile.name = name.to_string();
        profile.description = description.to_string();

        let snapshot = profile.clone();
        self.write_profile_file(&snapshot)?;
        Ok(())
    }

    pub fn delete(&mut self, id: &str) -> Result<(), ProfileError> {
        if BUILTIN_PROFILES.contains(&id) {
            return Err(ProfileError::Builtin(id.to_string()));
        }
        if self.profiles.remove(id).is_none() {
            return Err(ProfileError::NotFound(id.to_string()));
        }
        let path = self.profiles_dir.join(format!("{id}.json"));
        if path.exists() {
            std::fs::remove_file(path)?;
        }
        if self.active == id {
            self.active = "xbox".to_string();
        }
        Ok(())
    }

    pub fn export(&self, id: &str, dest: &Path) -> Result<(), ProfileError> {
        let profile = self
            .profiles
            .get(id)
            .ok_or_else(|| ProfileError::NotFound(id.to_string()))?;
        let json = serde_json::to_string_pretty(profile)?;
        std::fs::write(dest, json)?;
        Ok(())
    }

    pub fn import(&mut self, source: &Path) -> Result<String, ProfileError> {
        let text = std::fs::read_to_string(source)?;
        let mut profile: Profile = serde_json::from_str(&text)?;

        if profile.name.is_empty() {
            return Err(ProfileError::InvalidName);
        }
        if BUILTIN_PROFILES.contains(&profile.id.as_str()) {
            return Err(ProfileError::Builtin(profile.id.clone()));
        }

        let original = profile.id.clone();
        let mut counter = 2;
        while self.profiles.contains_key(&profile.id)
            || self.profiles_dir.join(format!("{}.json", profile.id)).exists()
        {
            profile.id = format!("{original}_imported_{counter}");
            counter += 1;
        }

        profile.normalize();
        self.write_profile_file(&profile)?;
        self.profiles.insert(profile.id.clone(), profile.clone());
        Ok(profile.id)
    }
}
