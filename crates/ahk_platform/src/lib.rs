//! Platform Abstraction Layer for AHK-RS
//!
//! This crate provides cross-platform abstractions for:
//! - Hotkey registration and handling
//! - Keyboard input simulation
//! - Window management
//! - Mouse input simulation

use thiserror::Error;

/// Result type for platform operations
pub type Result<T> = std::result::Result<T, PlatformError>;

/// Platform-specific errors
#[derive(Error, Debug)]
pub enum PlatformError {
    #[error("Hotkey registration failed: {message}")]
    HotkeyRegistrationFailed { message: String },

    #[error("Keyboard input failed: {message}")]
    KeyboardInputFailed { message: String },

    #[error("Window operation failed: {message}")]
    WindowOperationFailed { message: String },

    #[error("Mouse input failed: {message}")]
    MouseInputFailed { message: String },

    #[error("Platform not supported: {message}")]
    PlatformNotSupported { message: String },

    #[error("Permission denied: {message}")]
    PermissionDenied { message: String },

    #[error("Platform error: {message}")]
    Other { message: String },

    #[error("Initialization failed: {0}")]
    InitializationFailed(String),

    #[error("System error: {0}")]
    SystemError(String),

    #[error("Window not found: {0}")]
    WindowNotFound(usize),

    #[error("Unsupported operation: {0}")]
    UnsupportedOperation(String),
}

/// Modifier keys for hotkeys
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Modifiers {
    pub fn new() -> Self {
        Self {
            ctrl: false,
            alt: false,
            shift: false,
            win: false,
        }
    }

    pub fn ctrl() -> Self {
        Self { ctrl: true, ..Self::new() }
    }

    pub fn alt() -> Self {
        Self { alt: true, ..Self::new() }
    }

    pub fn shift() -> Self {
        Self { shift: true, ..Self::new() }
    }

    pub fn win() -> Self {
        Self { win: true, ..Self::new() }
    }

    pub fn with_ctrl(mut self) -> Self {
        self.ctrl = true;
        self
    }

    pub fn with_alt(mut self) -> Self {
        self.alt = true;
        self
    }

    pub fn with_shift(mut self) -> Self {
        self.shift = true;
        self
    }

    pub fn with_win(mut self) -> Self {
        self.win = true;
        self
    }
}

impl Default for Modifiers {
    fn default() -> Self {
        Self::new()
    }
}

/// Virtual key codes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VirtualKey {
    // Letters
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,

    // Numbers
    Num0, Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9,

    // Function keys
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,

    // Special keys
    Space,
    Enter,
    Tab,
    Escape,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,

    // Other
    Other(u32),
}

/// Hotkey identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HotkeyId(pub u32);

/// Window handle
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowHandle(pub usize);

/// Trait for hotkey registration and handling
pub trait HotkeyHook {
    /// Register a hotkey
    fn register(&mut self, modifiers: Modifiers, key: VirtualKey, callback: Box<dyn Fn() + Send + Sync>) -> Result<HotkeyId>;

    /// Unregister a hotkey
    fn unregister(&mut self, id: HotkeyId) -> Result<()>;

    /// Start the event loop (blocking)
    fn run_event_loop(&mut self) -> Result<()>;

    /// Stop the event loop
    fn stop_event_loop(&mut self) -> Result<()>;
}

/// Trait for keyboard input simulation
pub trait Keyboard {
    /// Send a string as keyboard input
    fn send_string(&self, text: &str) -> Result<()>;

    /// Send a key press
    fn send_key(&self, modifiers: Modifiers, key: VirtualKey) -> Result<()>;

    /// Send raw key down event
    fn key_down(&self, key: VirtualKey) -> Result<()>;

    /// Send raw key up event
    fn key_up(&self, key: VirtualKey) -> Result<()>;
}

/// Trait for window management
pub trait Window {
    /// Find a window by title
    fn find_by_title(&self, title: &str) -> Result<Option<WindowHandle>>;

    /// Find a window by class name
    fn find_by_class(&self, class_name: &str) -> Result<Option<WindowHandle>>;

    /// Activate a window
    fn activate(&self, handle: WindowHandle) -> Result<()>;

    /// Get window title
    fn get_title(&self, handle: WindowHandle) -> Result<String>;

    /// Set window title
    fn set_title(&self, handle: WindowHandle, title: &str) -> Result<()>;

    /// Get window position and size
    fn get_rect(&self, handle: WindowHandle) -> Result<(i32, i32, u32, u32)>;

    /// Set window position and size
    fn set_rect(&self, handle: WindowHandle, x: i32, y: i32, width: u32, height: u32) -> Result<()>;

    /// Minimize window
    fn minimize(&self, handle: WindowHandle) -> Result<()>;

    /// Maximize window
    fn maximize(&self, handle: WindowHandle) -> Result<()>;

    /// Restore window
    fn restore(&self, handle: WindowHandle) -> Result<()>;

    /// Close window
    fn close(&self, handle: WindowHandle) -> Result<()>;
}

/// Trait for mouse input simulation
pub trait Mouse {
    /// Move mouse to absolute position
    fn move_to(&self, x: i32, y: i32) -> Result<()>;

    /// Move mouse relative to current position
    fn move_relative(&self, dx: i32, dy: i32) -> Result<()>;

    /// Click mouse button
    fn click(&self, button: MouseButton) -> Result<()>;

    /// Press mouse button down
    fn button_down(&self, button: MouseButton) -> Result<()>;

    /// Release mouse button
    fn button_up(&self, button: MouseButton) -> Result<()>;

    /// Scroll mouse wheel
    fn scroll(&self, delta: i32) -> Result<()>;
}

/// Mouse buttons
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

// Platform-specific implementations
#[cfg(windows)]
pub mod windows;

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "macos")]
pub mod macos_real;

/// Configuration for platform implementation
pub struct PlatformConfig {
    pub use_real_implementation: bool,
}

impl Default for PlatformConfig {
    fn default() -> Self {
        Self {
            // 默认使用真实实现
            use_real_implementation: true,
        }
    }
}

/// Create platform-specific implementations
pub fn create_hotkey_hook() -> Result<Box<dyn HotkeyHook>> {
    create_hotkey_hook_with_config(&PlatformConfig::default())
}

/// Create platform-specific implementations with configuration
pub fn create_hotkey_hook_with_config(config: &PlatformConfig) -> Result<Box<dyn HotkeyHook>> {
    #[cfg(windows)]
    return Ok(Box::new(windows::WindowsHotkeyHook::new()?));

    #[cfg(target_os = "linux")]
    return Ok(Box::new(linux::LinuxHotkeyHook::new()?));

    #[cfg(target_os = "macos")]
    {
        if config.use_real_implementation {
            return Ok(Box::new(macos_real::RealMacOSHotkeyHook::new()?));
        } else {
            return Ok(Box::new(macos::MacOSHotkeyHook::new()?));
        }
    }

    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    Err(PlatformError::PlatformNotSupported {
        message: "Unsupported platform".to_string(),
    })
}

pub fn create_keyboard() -> Result<Box<dyn Keyboard>> {
    create_keyboard_with_config(&PlatformConfig::default())
}

pub fn create_keyboard_with_config(config: &PlatformConfig) -> Result<Box<dyn Keyboard>> {
    #[cfg(windows)]
    return Ok(Box::new(windows::WindowsKeyboard::new()?));

    #[cfg(target_os = "linux")]
    return Ok(Box::new(linux::LinuxKeyboard::new()?));

    #[cfg(target_os = "macos")]
    {
        if config.use_real_implementation {
            return Ok(Box::new(macos_real::RealMacOSKeyboard::new()?));
        } else {
            return Ok(Box::new(macos::MacOSKeyboard::new()?));
        }
    }

    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    Err(PlatformError::PlatformNotSupported {
        message: "Unsupported platform".to_string(),
    })
}

pub fn create_window_manager() -> Result<Box<dyn Window>> {
    create_window_manager_with_config(&PlatformConfig::default())
}

pub fn create_window_manager_with_config(config: &PlatformConfig) -> Result<Box<dyn Window>> {
    #[cfg(windows)]
    return Ok(Box::new(windows::WindowsWindowManager::new()?));

    #[cfg(target_os = "linux")]
    return Ok(Box::new(linux::LinuxWindowManager::new()?));

    #[cfg(target_os = "macos")]
    {
        if config.use_real_implementation {
            return Ok(Box::new(macos_real::RealMacOSWindowManager::new()?));
        } else {
            return Ok(Box::new(macos::MacOSWindowManager::new()?));
        }
    }

    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    Err(PlatformError::PlatformNotSupported {
        message: "Unsupported platform".to_string(),
    })
}

pub fn create_mouse() -> Result<Box<dyn Mouse>> {
    create_mouse_with_config(&PlatformConfig::default())
}

pub fn create_mouse_with_config(config: &PlatformConfig) -> Result<Box<dyn Mouse>> {
    #[cfg(windows)]
    return Ok(Box::new(windows::WindowsMouse::new()?));

    #[cfg(target_os = "linux")]
    return Ok(Box::new(linux::LinuxMouse::new()?));

    #[cfg(target_os = "macos")]
    {
        if config.use_real_implementation {
            return Ok(Box::new(macos_real::RealMacOSMouse::new()?));
        } else {
            return Ok(Box::new(macos::MacOSMouse::new()?));
        }
    }

    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    Err(PlatformError::PlatformNotSupported {
        message: "Unsupported platform".to_string(),
    })
}


