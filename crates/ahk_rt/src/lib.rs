//! AHK Runtime - Embeddable AutoHotkey Engine
//!
//! This crate provides a high-level API for embedding AutoHotkey functionality
//! into Rust applications.

use ahk_core::{Parser, VirtualMachine, Script, AhkError as CoreError};
use ahk_platform::{create_hotkey_hook, create_keyboard, create_window_manager, create_mouse};
use std::path::Path;
use thiserror::Error;
use tracing::{debug, info, error};

/// Result type for runtime operations
pub type Result<T> = std::result::Result<T, Error>;

/// Runtime errors
#[derive(Error, Debug)]
pub enum Error {
    #[error("Core error: {0}")]
    Core(#[from] CoreError),

    #[error("Platform error: {0}")]
    Platform(#[from] ahk_platform::PlatformError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Engine error: {message}")]
    Engine { message: String },
}

/// AutoHotkey Engine
///
/// This is the main entry point for running AutoHotkey scripts.
/// It combines the parser, virtual machine, and platform abstractions
/// into a single easy-to-use interface.
pub struct Engine {
    vm: VirtualMachine,
    script: Option<Script>,
}

impl Engine {
    /// Create a new engine
    pub fn new() -> Self {
        info!("Creating new AHK engine");
        Self {
            vm: VirtualMachine::new(),
            script: None,
        }
    }

    /// Create a new engine with platform support
    pub fn new_with_platform() -> Result<Self> {
        info!("Creating new AHK engine with platform support");
        let vm = VirtualMachine::new_with_real_hotkeys()
            .map_err(|e| Error::Core(e))?;
        Ok(Self {
            vm,
            script: None,
        })
    }

    /// Load a script from a string
    pub fn load_script(&mut self, source: &str) -> Result<()> {
        debug!("Loading script from string ({} chars)", source.len());

        let mut parser = Parser::new(source)?;
        let script = parser.parse()?;

        debug!("Parsed script with {} statements", script.statements.len());
        self.script = Some(script);

        Ok(())
    }

    /// Load a script from a file
    pub fn load_file<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let path = path.as_ref();
        info!("Loading script from file: {}", path.display());

        let source = std::fs::read_to_string(path)?;
        self.load_script(&source)
    }

    /// Execute the loaded script
    pub fn run(&mut self) -> Result<()> {
        if let Some(ref script) = self.script {
            info!("Executing script");
            self.vm.execute(script)?;
            Ok(())
        } else {
            Err(Error::Engine {
                message: "No script loaded".to_string(),
            })
        }
    }

    /// Execute a script from a string (convenience method)
    pub fn execute_script(&mut self, source: &str) -> Result<()> {
        self.load_script(source)?;
        self.run()
    }

    /// Execute a script from a file (convenience method)
    pub fn execute_file<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        self.load_file(path)?;
        self.run()
    }

    /// Get all variables from the VM (for debugging)
    pub fn get_variables(&self) -> std::collections::HashMap<String, ahk_core::Value> {
        self.vm.get_all_variables()
    }

    /// Check if a script is loaded
    pub fn has_script(&self) -> bool {
        self.script.is_some()
    }

    /// Clear the loaded script
    pub fn clear_script(&mut self) {
        debug!("Clearing loaded script");
        self.script = None;
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Platform Manager
///
/// Provides access to platform-specific functionality like hotkeys,
/// keyboard input, window management, and mouse control.
pub struct PlatformManager {
    _hotkey_hook: Option<Box<dyn ahk_platform::HotkeyHook>>,
    _keyboard: Option<Box<dyn ahk_platform::Keyboard>>,
    _window_manager: Option<Box<dyn ahk_platform::Window>>,
    _mouse: Option<Box<dyn ahk_platform::Mouse>>,
}

impl PlatformManager {
    /// Create a new platform manager
    pub fn new() -> Result<Self> {
        info!("Creating platform manager");

        Ok(Self {
            _hotkey_hook: None,
            _keyboard: None,
            _window_manager: None,
            _mouse: None,
        })
    }

    /// Initialize hotkey support
    pub fn init_hotkeys(&mut self) -> Result<()> {
        debug!("Initializing hotkey support");

        match create_hotkey_hook() {
            Ok(hook) => {
                self._hotkey_hook = Some(hook);
                info!("Hotkey support initialized");
                Ok(())
            }
            Err(e) => {
                error!("Failed to initialize hotkey support: {}", e);
                Err(Error::Platform(e))
            }
        }
    }

    /// Initialize keyboard support
    pub fn init_keyboard(&mut self) -> Result<()> {
        debug!("Initializing keyboard support");

        match create_keyboard() {
            Ok(keyboard) => {
                self._keyboard = Some(keyboard);
                info!("Keyboard support initialized");
                Ok(())
            }
            Err(e) => {
                error!("Failed to initialize keyboard support: {}", e);
                Err(Error::Platform(e))
            }
        }
    }

    /// Initialize window management support
    pub fn init_window_manager(&mut self) -> Result<()> {
        debug!("Initializing window management support");

        match create_window_manager() {
            Ok(wm) => {
                self._window_manager = Some(wm);
                info!("Window management support initialized");
                Ok(())
            }
            Err(e) => {
                error!("Failed to initialize window management support: {}", e);
                Err(Error::Platform(e))
            }
        }
    }

    /// Initialize mouse support
    pub fn init_mouse(&mut self) -> Result<()> {
        debug!("Initializing mouse support");

        match create_mouse() {
            Ok(mouse) => {
                self._mouse = Some(mouse);
                info!("Mouse support initialized");
                Ok(())
            }
            Err(e) => {
                error!("Failed to initialize mouse support: {}", e);
                Err(Error::Platform(e))
            }
        }
    }

    /// Initialize all platform features
    pub fn init_all(&mut self) -> Result<()> {
        info!("Initializing all platform features");

        // Don't fail if some features are not available on the current platform
        let _ = self.init_hotkeys();
        let _ = self.init_keyboard();
        let _ = self.init_window_manager();
        let _ = self.init_mouse();

        Ok(())
    }
}

impl Default for PlatformManager {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self {
            _hotkey_hook: None,
            _keyboard: None,
            _window_manager: None,
            _mouse: None,
        })
    }
}

/// Complete AHK Runtime
///
/// Combines the engine and platform manager for a complete
/// AutoHotkey runtime environment.
pub struct Runtime {
    pub engine: Engine,
    pub platform: PlatformManager,
}

impl Runtime {
    /// Create a new runtime
    pub fn new() -> Result<Self> {
        info!("Creating new AHK runtime");

        let engine = Engine::new();
        let mut platform = PlatformManager::new()?;

        // Initialize platform features
        platform.init_all()?;

        Ok(Self { engine, platform })
    }

    /// Create a new runtime with platform support
    pub fn new_with_platform() -> Result<Self> {
        info!("Creating new AHK runtime with platform support");

        let engine = Engine::new_with_platform()?;
        let mut platform = PlatformManager::new()?;

        // Initialize platform features
        platform.init_all()?;

        Ok(Self { engine, platform })
    }

    /// Execute a script with full platform support
    pub fn execute_script(&mut self, source: &str) -> Result<()> {
        info!("Executing script with runtime");
        self.engine.execute_script(source)
    }

    /// Execute a script file with full platform support
    pub fn execute_file<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        info!("Executing script file with runtime: {}", path.as_ref().display());
        self.engine.execute_file(path)
    }

    /// Execute a script file with automatic daemon mode detection
    pub fn execute_with_daemon<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let path = path.as_ref();
        info!("Executing script with daemon detection: {}", path.display());

        // 1. 执行脚本
        self.engine.execute_file(path)?;

        // 2. 检查是否有热键
        if self.engine.vm.has_hotkeys() {
            info!("检测到 {} 个热键，自动进入常驻模式", self.engine.vm.hotkey_count());
            self.start_daemon_mode()?;
        } else {
            info!("未检测到热键，脚本执行完成");
        }

        Ok(())
    }

    /// Execute a script file and test hotkey callbacks
    pub fn execute_with_hotkey_test<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let path = path.as_ref();
        info!("Executing script with hotkey callback testing: {}", path.display());

        // 1. 执行脚本
        self.engine.execute_file(path)?;

        // 2. 检查是否有热键
        if self.engine.vm.has_hotkeys() {
            info!("检测到 {} 个热键，开始测试回调", self.engine.vm.hotkey_count());

            // 3. 测试热键回调
            self.engine.vm.test_hotkey_callbacks()?;

            info!("热键回调测试完成");
        } else {
            info!("未检测到热键，无需测试回调");
        }

        Ok(())
    }

    /// Start daemon mode for hotkey monitoring
    pub fn start_daemon_mode(&mut self) -> Result<()> {
        info!("Starting daemon mode");
        self.engine.vm.enter_daemon_mode().map_err(|e| Error::Core(e))
    }

    /// Check if the runtime has hotkeys registered
    pub fn has_hotkeys(&self) -> bool {
        self.engine.vm.has_hotkeys()
    }

    /// Get the number of registered hotkeys
    pub fn hotkey_count(&self) -> usize {
        self.engine.vm.hotkey_count()
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self {
            engine: Engine::new(),
            platform: PlatformManager::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = Engine::new();
        assert!(!engine.has_script());
    }

    #[test]
    fn test_script_loading() {
        let mut engine = Engine::new();
        let result = engine.load_script("x := 42");
        assert!(result.is_ok());
        assert!(engine.has_script());
    }

    #[test]
    fn test_script_execution() {
        let mut engine = Engine::new();
        let result = engine.execute_script("x := 1 + 2");
        assert!(result.is_ok());

        let vars = engine.get_variables();
        assert!(vars.contains_key("x"));
    }

    #[test]
    fn test_platform_manager_creation() {
        let result = PlatformManager::new();
        assert!(result.is_ok());
    }

    #[test]
    fn test_runtime_creation() {
        let result = Runtime::new();
        // This might fail on some platforms, which is expected
        // The test just ensures the API works
        let _ = result;
    }
}
