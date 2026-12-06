//! User appearance preferences (theme, typography, motion).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub const THEME_SYSTEM: &str = "system";
pub const THEME_LIGHT: &str = "light";
pub const THEME_DARK: &str = "dark";
pub const THEME_HIGH_CONTRAST: &str = "high_contrast";
pub const THEME_SEPIA: &str = "sepia";

pub const THEMES: &[&str] = &[
    THEME_SYSTEM,
    THEME_LIGHT,
    THEME_DARK,
    THEME_HIGH_CONTRAST,
    THEME_SEPIA,
];

pub const DENSITY_COMPACT: &str = "compact";
pub const DENSITY_COMFORTABLE: &str = "comfortable";

pub const DENSITIES: &[&str] = &[DENSITY_COMPACT, DENSITY_COMFORTABLE];

/// Font size as a percentage of the base (87–138). Steps: 87, 100, 112, 125, 138.
pub const FONT_SIZE_MIN: i32 = 87;
pub const FONT_SIZE_MAX: i32 = 138;
pub const FONT_SIZE_DEFAULT: i32 = 100;

/// Self-hosted UI body fonts (Latin + Cyrillic). Default for fresh installs / unset prefs.
pub const FONT_FAMILY_INTER: &str = "inter";
pub const FONT_FAMILY_IBM_PLEX_SANS: &str = "ibm_plex_sans";
pub const FONT_FAMILY_NOTO_SANS: &str = "noto_sans";
pub const FONT_FAMILY_SOURCE_SANS_3: &str = "source_sans_3";

pub const FONT_FAMILIES: &[&str] = &[
    FONT_FAMILY_INTER,
    FONT_FAMILY_IBM_PLEX_SANS,
    FONT_FAMILY_NOTO_SANS,
    FONT_FAMILY_SOURCE_SANS_3,
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub struct UserPreferences {
    /// `system` | `light` | `dark` | `high_contrast` | `sepia`
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Base font scale percent (87–138).
    #[serde(default = "default_font_size")]
    pub font_size: i32,
    /// UI body font family id (`inter` default). See `FONT_FAMILIES`.
    #[serde(default = "default_font_family")]
    pub font_family: String,
    /// `compact` | `comfortable`
    #[serde(default = "default_density")]
    pub density: String,
    /// `None` = follow `prefers-reduced-motion`; `Some(true/false)` overrides.
    #[serde(default)]
    pub reduced_motion: Option<bool>,
    /// Email notification preference.
    #[serde(default = "default_true")]
    pub notify_email: bool,
    /// In-app notification preference.
    #[serde(default = "default_true")]
    pub notify_in_app: bool,
    /// Notify on test-run status updates.
    #[serde(default = "default_true")]
    pub notify_run_updates: bool,
    /// Character-key result shortcuts (P/F/B/S). Default on; WCAG SC 2.1.4.
    #[serde(default = "default_true")]
    pub character_key_shortcuts: bool,
}

fn default_theme() -> String {
    THEME_SYSTEM.to_string()
}

fn default_font_size() -> i32 {
    FONT_SIZE_DEFAULT
}

fn default_font_family() -> String {
    FONT_FAMILY_INTER.to_string()
}

fn default_density() -> String {
    DENSITY_COMFORTABLE.to_string()
}

fn default_true() -> bool {
    true
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            font_size: default_font_size(),
            font_family: default_font_family(),
            density: default_density(),
            reduced_motion: None,
            notify_email: true,
            notify_in_app: true,
            notify_run_updates: true,
            character_key_shortcuts: true,
        }
    }
}

impl UserPreferences {
    pub fn from_value(value: &serde_json::Value) -> Self {
        let mut prefs: Self = serde_json::from_value(value.clone()).unwrap_or_default();
        // Invalid / legacy values fall back to Inter (fresh-install default).
        if validate_font_family(&prefs.font_family).is_err() {
            prefs.font_family = default_font_family();
        }
        if validate_theme(&prefs.theme).is_err() {
            prefs.theme = default_theme();
        }
        prefs
    }

    pub fn to_value(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or_else(|_| serde_json::json!({}))
    }

    /// Merge partial updates; validate and clamp.
    pub fn merge_update(&mut self, patch: &UpdatePreferences) -> Result<(), String> {
        if let Some(theme) = patch.theme.as_deref() {
            let t = theme.trim().to_lowercase().replace('-', "_");
            if !THEMES.contains(&t.as_str()) {
                return Err(format!(
                    "invalid theme '{theme}'; expected one of {}",
                    THEMES.join(", ")
                ));
            }
            self.theme = t;
        }
        if let Some(font_size) = patch.font_size {
            if !(FONT_SIZE_MIN..=FONT_SIZE_MAX).contains(&font_size) {
                return Err(format!(
                    "font_size must be between {FONT_SIZE_MIN} and {FONT_SIZE_MAX}"
                ));
            }
            self.font_size = font_size;
        }
        if let Some(font_family) = patch.font_family.as_deref() {
            self.font_family = validate_font_family(font_family)?;
        }
        if let Some(density) = patch.density.as_deref() {
            let d = density.trim().to_lowercase();
            if !DENSITIES.contains(&d.as_str()) {
                return Err(format!(
                    "invalid density '{density}'; expected one of {}",
                    DENSITIES.join(", ")
                ));
            }
            self.density = d;
        }
        // `Some(None)` clears override; `None` leaves unchanged; `Some(Some(v))` sets.
        if let Some(rm) = &patch.reduced_motion {
            self.reduced_motion = *rm;
        }
        if let Some(v) = patch.notify_email {
            self.notify_email = v;
        }
        if let Some(v) = patch.notify_in_app {
            self.notify_in_app = v;
        }
        if let Some(v) = patch.notify_run_updates {
            self.notify_run_updates = v;
        }
        if let Some(v) = patch.character_key_shortcuts {
            self.character_key_shortcuts = v;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct UpdatePreferences {
    pub theme: Option<String>,
    pub font_size: Option<i32>,
    pub font_family: Option<String>,
    pub density: Option<String>,
    /// Pass `null` explicitly to clear override and follow system again.
    #[serde(default, deserialize_with = "deserialize_optional_bool")]
    pub reduced_motion: Option<Option<bool>>,
    pub notify_email: Option<bool>,
    pub notify_in_app: Option<bool>,
    pub notify_run_updates: Option<bool>,
    pub character_key_shortcuts: Option<bool>,
}

fn deserialize_optional_bool<'de, D>(deserializer: D) -> Result<Option<Option<bool>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(Some(Option::<bool>::deserialize(deserializer)?))
}

pub fn validate_theme(theme: &str) -> Result<String, String> {
    let t = theme.trim().to_lowercase().replace('-', "_");
    if THEMES.contains(&t.as_str()) {
        Ok(t)
    } else {
        Err(format!(
            "invalid theme '{theme}'; expected one of {}",
            THEMES.join(", ")
        ))
    }
}

pub fn validate_font_family(font_family: &str) -> Result<String, String> {
    let f = font_family.trim().to_lowercase().replace('-', "_");
    if FONT_FAMILIES.contains(&f.as_str()) {
        Ok(f)
    } else {
        Err(format!(
            "invalid font_family '{font_family}'; expected one of {}",
            FONT_FAMILIES.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_system_comfortable() {
        let p = UserPreferences::default();
        assert_eq!(p.theme, THEME_SYSTEM);
        assert_eq!(p.density, DENSITY_COMFORTABLE);
        assert_eq!(p.font_size, 100);
        assert_eq!(p.font_family, FONT_FAMILY_INTER);
        assert_eq!(p.reduced_motion, None);
        assert!(p.character_key_shortcuts);
    }

    #[test]
    fn missing_character_key_shortcuts_defaults_on() {
        let p = UserPreferences::from_value(&serde_json::json!({
            "theme": "dark"
        }));
        assert!(p.character_key_shortcuts);
    }

    #[test]
    fn merge_toggles_character_key_shortcuts() {
        let mut p = UserPreferences::default();
        p.merge_update(&UpdatePreferences {
            character_key_shortcuts: Some(false),
            ..Default::default()
        })
        .unwrap();
        assert!(!p.character_key_shortcuts);
    }

    #[test]
    fn missing_font_family_in_json_defaults_to_inter() {
        let p = UserPreferences::from_value(&serde_json::json!({
            "theme": "dark",
            "font_size": 112
        }));
        assert_eq!(p.font_family, FONT_FAMILY_INTER);
        assert_eq!(p.theme, "dark");
    }

    #[test]
    fn merge_rejects_unknown_font_family() {
        let mut p = UserPreferences::default();
        let err = p
            .merge_update(&UpdatePreferences {
                font_family: Some("comic_sans".into()),
                ..Default::default()
            })
            .unwrap_err();
        assert!(err.contains("invalid font_family"));
    }

    #[test]
    fn merge_accepts_font_family_aliases() {
        let mut p = UserPreferences::default();
        p.merge_update(&UpdatePreferences {
            font_family: Some("ibm-plex-sans".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(p.font_family, FONT_FAMILY_IBM_PLEX_SANS);
    }

    #[test]
    fn merge_rejects_bad_theme() {
        let mut p = UserPreferences::default();
        let err = p
            .merge_update(&UpdatePreferences {
                theme: Some("neon".into()),
                ..Default::default()
            })
            .unwrap_err();
        assert!(err.contains("invalid theme"));
    }

    #[test]
    fn merge_accepts_high_contrast_alias() {
        let mut p = UserPreferences::default();
        p.merge_update(&UpdatePreferences {
            theme: Some("high-contrast".into()),
            font_size: Some(112),
            density: Some("compact".into()),
            reduced_motion: Some(Some(true)),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(p.theme, THEME_HIGH_CONTRAST);
        assert_eq!(p.font_size, 112);
        assert_eq!(p.density, DENSITY_COMPACT);
        assert_eq!(p.reduced_motion, Some(true));
    }
}
