//! What differs between Android and the desktop.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::{Session, plugin, volume};

#[cfg(not(target_os = "android"))]
mod desktop;
#[cfg(not(target_os = "android"))]
pub use desktop::{Session, plugin, volume};
