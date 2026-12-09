//! The Dock icon follows the window: closing to the menu bar takes the app out of the Dock and
//! Cmd-Tab, and opening it again (the menu bar's Open, or launching it from Applications) brings it
//! back. Only macOS keeps an icon for a windowless app; elsewhere these do nothing.

#[cfg(target_os = "macos")]
mod imp {
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

    fn app() -> Option<Retained<NSApplication>> {
        MainThreadMarker::new().map(NSApplication::sharedApplication)
    }

    /// Out of the Dock, and deactivated, so a later launch from Finder is an activation to notice.
    pub fn hide() {
        if let Some(app) = app() {
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
            app.hide(None);
        }
    }

    pub fn show() {
        if let Some(app) = app() {
            app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
            // `activate` is macOS 14+; this one works on every version the app supports.
            #[allow(deprecated)]
            app.activateIgnoringOtherApps(true);
        }
    }

    /// Something activated the app while it had no window: Finder, Spotlight, `open -a`. A menu
    /// bar click does not activate it.
    pub fn activated() -> bool {
        app().is_some_and(|app| app.isActive())
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn hide() {}
    pub fn show() {}
    pub fn activated() -> bool {
        false
    }
}

pub use imp::{activated, hide, show};
