//! Internationalization support (English and Spanish)
//!
//! Automatically detects user language from system locale (LANG / LC_ALL environment variables)
//! and provides translated strings for CLI messages.
//!
//! # Supported Languages
//!
//! - **English** (En) - Default
//! - **Spanish** (Es) - Spanish translations with English fallback
//!
//! # Translation Keys
//!
//! All keys have translations for both languages. If a Spanish translation is missing,
//! the English version is used as fallback.

/// Supported language codes
///
/// Detected automatically from system locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// English (default)
    En,
    /// Spanish
    Es,
}

/// Internationalization context
///
/// Handles language detection and translation lookup.
pub struct I18n {
    /// Detected user language
    pub lang: Lang,
}

impl I18n {
    /// Detect user language from system locale
    ///
    /// Reads the `LANG` or `LC_ALL` environment variables to determine the language.
    /// Falls back to English if detection fails or language is not supported.
    ///
    /// # Returns
    ///
    /// An `I18n` context with the detected language.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let i18n = I18n::detect();
    /// // On Spanish system: i18n.lang == Lang::Es
    /// // Otherwise: i18n.lang == Lang::En
    /// ```
    pub fn detect() -> Self {
        let locale = sys_locale::get_locale().unwrap_or_default().to_lowercase();
        let lang = if locale.starts_with("es") {
            Lang::Es
        } else {
            Lang::En
        };
        Self { lang }
    }

    /// Get a translated string for the given key
    ///
    /// Returns the translation in the detected language. If the Spanish translation
    /// is missing, falls back to English. Returns empty string if key not found.
    ///
    /// # Arguments
    ///
    /// * `key` - Translation key (e.g., "installing", "switched")
    ///
    /// # Returns
    ///
    /// Translated string in the appropriate language, or empty string if not found.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let i18n = I18n::detect();
    /// eprintln!("{}...", i18n.t("installing"));
    /// // Prints "Installing JDK..." (English) or "Instalando JDK..." (Spanish)
    /// ```
    pub fn t(&self, key: &str) -> &'static str {
        match self.lang {
            Lang::En => EN.get(key).unwrap_or(""),
            Lang::Es => ES.get(key).or_else(|| EN.get(key)).unwrap_or(""),
        }
    }
}

struct StringTable(&'static [(&'static str, &'static str)]);

impl StringTable {
    fn get(&self, key: &str) -> Option<&'static str> {
        self.0.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }
}

static EN: StringTable = StringTable(&[
    ("run_help", "Run `jvm help` for usage information."),
    ("installing", "Installing JDK"),
    ("already_installed", "Already installed. Use `jvm use` to activate it."),
    ("installed_ok", "JDK installed successfully"),
    ("no_versions", "No JDK versions installed yet. Run `jvm install <version>`."),
    ("current_none", "No active JDK. Run `jvm use <version>`."),
    ("switched", "Switched to JDK"),
    ("not_installed", "Version not installed. Run `jvm install"),
    ("removed", "Removed JDK"),
    ("not_found", "Version not found:"),
    ("default_set", "Default version set to JDK"),
    ("shell_hint_bash_zsh", "Add the following to your ~/.bashrc or ~/.zshrc:"),
    ("shell_hint_fish", "Add the following to ~/.config/fish/config.fish:"),
    ("shell_hint_ps", "Add the following to your PowerShell profile:"),
    ("unknown_shell", "Unknown shell. Supported: bash, zsh, fish, powershell"),
    ("fetching", "Fetching available versions…"),
    ("lts_label", "LTS"),
]);

static ES: StringTable = StringTable(&[
    ("run_help", "Ejecuta `jvm help` para ver el uso."),
    ("installing", "Instalando JDK"),
    ("already_installed", "Ya instalado. Usa `jvm use` para activarlo."),
    ("installed_ok", "JDK instalado correctamente"),
    ("no_versions", "No hay versiones instaladas. Ejecuta `jvm install <versión>`."),
    ("current_none", "No hay JDK activo. Ejecuta `jvm use <versión>`."),
    ("switched", "Cambiado a JDK"),
    ("not_installed", "Versión no instalada. Ejecuta `jvm install"),
    ("removed", "Eliminado JDK"),
    ("not_found", "Versión no encontrada:"),
    ("default_set", "Versión predeterminada establecida en JDK"),
    ("shell_hint_bash_zsh", "Añade lo siguiente a tu ~/.bashrc o ~/.zshrc:"),
    ("shell_hint_fish", "Añade lo siguiente a ~/.config/fish/config.fish:"),
    ("shell_hint_ps", "Añade lo siguiente a tu perfil de PowerShell:"),
    ("unknown_shell", "Shell desconocido. Soportados: bash, zsh, fish, powershell"),
    ("fetching", "Obteniendo versiones disponibles…"),
    ("lts_label", "LTS"),
]);
