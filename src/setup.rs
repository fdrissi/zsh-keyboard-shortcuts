//! Terminals type symbols such as ∫ with Option until told to use it for shortcuts.

use crate::sheet::Setup;
use objc2_core_foundation::{
    CFArray, CFBoolean, CFDictionary, CFNumber, CFPreferencesCopyAppValue, CFRetained, CFString, CFType,
};
use std::env::var;
use std::fs::read_to_string;

const ITERM: Setup =
    ["These keys are off. Turn them on in iTerm:", "Settings › Profiles › Keys › Left option key › Esc+"];
const TERMINAL: Setup =
    ["These keys are off. Turn them on in Terminal:", "Settings › Profiles › Keyboard › Use Option as Meta Key"];
const VS_CODE: Setup =
    ["These keys are off. Turn them on in VS Code:", "Settings › Terminal › Integrated: Mac Option Is Meta"];

type Dictionary = CFDictionary<CFString, CFType>;

/// The setting to change before Option shortcuts work, or `None` if they already do.
pub fn option_key() -> Option<Setup> {
    match var("TERM_PROGRAM").ok()?.as_str() {
        "iTerm.app" => {
            let name = var("ITERM_PROFILE").ok()?;
            let profiles = setting("com.googlecode.iterm2", "New Bookmarks")?.downcast::<CFArray>().ok()?;
            // SAFETY: every element is checked before use.
            let profiles: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(profiles) };
            let profile = profiles
                .iter()
                .filter_map(dictionary)
                .find(|p| value(p, "Name").is_some_and(|n| n.downcast_ref::<CFString>().is_some_and(|n| n.to_string() == name)))?;
            (!is_on(value(&profile, "Option Key Sends"))).then_some(ITERM)
        }
        "Apple_Terminal" => {
            let all = setting("com.apple.Terminal", "Window Settings").and_then(dictionary);
            let name = setting("com.apple.Terminal", "Default Window Settings").and_then(|n| n.downcast::<CFString>().ok());
            let profile = all.zip(name).and_then(|(all, name)| all.get(&name)).and_then(dictionary);
            (!is_on(profile.and_then(|p| value(&p, "useOptionAsMetaKey")))).then_some(TERMINAL)
        }
        // Cursor and other editors made from VS Code go by the same name, but keep their settings elsewhere.
        "vscode" if var("__CFBundleIdentifier").as_deref() == Ok("com.microsoft.VSCode") => {
            let path = var("HOME").ok()? + "/Library/Application Support/Code/User/settings.json";
            (!vs_code_is_on(&read_to_string(path).unwrap_or_default())).then_some(VS_CODE)
        }
        _ => None,
    }
}

fn vs_code_is_on(settings: &str) -> bool {
    let name = "\"terminal.integrated.macOptionIsMeta\":";
    settings.lines().any(|l| l.trim().strip_prefix(name).is_some_and(|v| v.trim().starts_with("true")))
}

fn setting(app: &str, key: &str) -> Option<CFRetained<CFType>> {
    CFPreferencesCopyAppValue(&CFString::from_str(key), &CFString::from_str(app))
}

fn dictionary(value: CFRetained<CFType>) -> Option<CFRetained<Dictionary>> {
    let value = value.downcast::<CFDictionary>().ok()?;
    // SAFETY: dictionaries in preferences always have text keys.
    Some(unsafe { CFRetained::cast_unchecked(value) })
}

fn value(dictionary: &Dictionary, key: &str) -> Option<CFRetained<CFType>> {
    dictionary.get(&CFString::from_str(key))
}

fn is_on(value: Option<CFRetained<CFType>>) -> bool {
    value.is_some_and(|v| match v.downcast_ref::<CFNumber>() {
        Some(number) => number.as_i64() != Some(0),
        None => v.downcast_ref::<CFBoolean>().is_some_and(CFBoolean::as_bool),
    })
}

#[cfg(test)]
mod tests {
    use super::vs_code_is_on;

    #[test]
    fn reads_the_vs_code_setting() {
        assert!(vs_code_is_on("{\n  \"a\": 1,\n  \"terminal.integrated.macOptionIsMeta\": true,\n}"));
        assert!(!vs_code_is_on("{\n  \"terminal.integrated.macOptionIsMeta\": false\n}"));
        assert!(!vs_code_is_on("{\n  // \"terminal.integrated.macOptionIsMeta\": true\n}"));
        assert!(!vs_code_is_on(""));
    }
}
