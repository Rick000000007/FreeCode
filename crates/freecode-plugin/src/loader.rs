use super::sdk::{Plugin, PluginContext};
use freecode_core::Result;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tracing::{debug, error, info, warn};

/// Loads and manages plugins
pub struct PluginLoader {
    plugins: HashMap<String, Box<dyn Plugin>>,
    plugin_dirs: Vec<PathBuf>,
}

impl PluginLoader {
    pub fn new() -> Self {
        let mut dirs = vec![];
        
        // Add default plugin directories
        if let Some(config_dir) = freecode_core::config::FreeCodeConfig::config_dir() {
            dirs.push(config_dir.join("plugins"));
        }
        if let Some(data_dir) = freecode_core::config::FreeCodeConfig::data_dir() {
            dirs.push(data_dir.join("plugins"));
        }
        
        Self {
            plugins: HashMap::new(),
            plugin_dirs: dirs,
        }
    }

    pub fn with_plugin_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.plugin_dirs.push(dir.into());
        self
    }

    /// Discover and load all available plugins
    pub fn load_all(&mut self, ctx: &PluginContext) -> Result<usize> {
        let mut loaded = 0;
        
        for dir in &self.plugin_dirs {
            if !dir.exists() {
                continue;
            }
            
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_dir() || path.extension().map(|e| e == "fc-plugin").unwrap_or(false) {
                        match self.load_from_directory(&path, ctx) {
                            Ok(name) => {
                                info!("Loaded plugin: {}", name);
                                loaded += 1;
                            }
                            Err(e) => {
                                warn!("Failed to load plugin from {:?}: {}", path, e);
                            }
                        }
                    }
                }
            }
        }
        
        info!("Loaded {} plugins", loaded);
        Ok(loaded)
    }

    /// Load a plugin from a directory
    fn load_from_directory(&mut self, path: &Path, ctx: &PluginContext) -> Result<String> {
        let manifest_path = path.join("manifest.json");
        
        if !manifest_path.exists() {
            return Err(freecode_core::FreeCodeError::Plugin {
                name: path.display().to_string(),
                message: "No manifest.json found".to_string(),
            });
        }
        
        let manifest_content = std::fs::read_to_string(&manifest_path)?;
        let manifest: super::sdk::PluginManifest = serde_json::from_str(&manifest_content)
            .map_err(|e| freecode_core::FreeCodeError::Plugin {
                name: path.display().to_string(),
                message: format!("Invalid manifest: {}", e),
            })?;
        
        debug!("Loading plugin: {} v{}", manifest.name, manifest.version);
        
        // For now, we register the manifest but the actual plugin loading
        // would involve dynamic library loading or script execution
        let name = manifest.name.clone();
        
        // Placeholder: In a full implementation, this would dynamically load
        // the plugin library and create the plugin instance
        
        Ok(name)
    }

    /// Get a loaded plugin by name
    pub fn get(&self, name: &str) -> Option<&dyn Plugin> {
        self.plugins.get(name).map(|p| p.as_ref())
    }

    /// Get a mutable reference to a loaded plugin
    pub fn get_mut(&mut self, name: &str) -> Option<&mut dyn Plugin> {
        self.plugins.get_mut(name).map(|p| p.as_mut())
    }

    /// List all loaded plugins
    pub fn list(&self) -> Vec<&str> {
        self.plugins.keys().map(|k| k.as_str()).collect()
    }

    /// Check if a plugin is loaded
    pub fn is_loaded(&self, name: &str) -> bool {
        self.plugins.contains_key(name)
    }

    /// Unload a plugin
    pub fn unload(&mut self, name: &str) -> Result<()> {
        if let Some(mut plugin) = self.plugins.remove(name) {
            if let Err(e) = plugin.shutdown() {
                warn!("Plugin '{}' shutdown error: {}", name, e);
            }
        }
        info!("Unloaded plugin: {}", name);
        Ok(())
    }

    /// Unload all plugins
    pub fn unload_all(&mut self) {
        for (name, mut plugin) in self.plugins.drain() {
            if let Err(e) = plugin.shutdown() {
                warn!("Plugin '{}' shutdown error: {}", name, e);
            }
        }
    }
}

impl Default for PluginLoader {
    fn default() -> Self {
        Self::new()
    }
}
