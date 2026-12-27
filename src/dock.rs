//! Typed Dock values, managed-preference guard and recoverable pair transaction.
use crate::R;
use serde::{Deserialize, Serialize};
use std::ffi::{c_void, CString};
type CF = *const c_void;
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFPreferencesCurrentUser: CF;
    static kCFPreferencesAnyHost: CF;
    static kCFBooleanFalse: CF;
    fn CFStringCreateWithCString(a: CF, s: *const i8, enc: u32) -> CF;
    fn CFPreferencesAppValueIsForced(key: CF, app: CF) -> u8;
    fn CFPreferencesSynchronize(app: CF, user: CF, host: CF) -> u8;
    fn CFPreferencesCopyValue(key: CF, app: CF, user: CF, host: CF) -> CF;
    fn CFPreferencesSetValue(key: CF, value: CF, app: CF, user: CF, host: CF);
    fn CFEqual(a: CF, b: CF) -> u8;
    fn CFGetTypeID(a: CF) -> usize;
    fn CFRelease(a: CF);
}
struct Owned(CF);
impl Owned {
    fn string(s: &str) -> R<Self> {
        let raw = unsafe {
            CFStringCreateWithCString(
                std::ptr::null(),
                CString::new(s).map_err(|_| "Invalid key")?.as_ptr(),
                0x08000100,
            )
        };
        if raw.is_null() {
            Err("CFString allocation failed".into())
        } else {
            Ok(Self(raw))
        }
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
pub enum Value {
    Absent,
    Target,
    Custom,
    Managed,
}
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum State {
    #[default]
    Free,
    Writing,
    Owned,
    Removing,
}
pub trait Preferences {
    fn get(&self, i: usize) -> R<Value>;
    fn set(&self, i: usize, on: bool) -> R<()>;
    fn reload(&self) -> R<()>;
}
pub struct Dock;
const KEYS: [&str; 2] = ["launchanim", "mineffect"];
fn access(domain: &str, i: usize, change: Option<bool>) -> R<Value> {
    let app = Owned::string(domain)?;
    let key = Owned::string(KEYS[i])?;
    let scale = Owned::string("scale")?;
    // CF Copy/Create results are owned. Global constants are borrowed.
    unsafe {
        let expected = if i == 0 { kCFBooleanFalse } else { scale.0 };
        let sync = || {
            CFPreferencesSynchronize(app.0, kCFPreferencesCurrentUser, kCFPreferencesAnyHost) != 0
        };
        if !sync() {
            return Err("Dock preference sync failed".into());
        }
        if CFPreferencesAppValueIsForced(key.0, app.0) != 0 {
            return Ok(Value::Managed);
        }
        let v = CFPreferencesCopyValue(
            key.0,
            app.0,
            kCFPreferencesCurrentUser,
            kCFPreferencesAnyHost,
        );
        let current = if v.is_null() {
            Value::Absent
        } else {
            let value = Owned(v);
            if CFGetTypeID(value.0) == CFGetTypeID(expected) && CFEqual(value.0, expected) != 0 {
                Value::Target
            } else {
                Value::Custom
            }
        };
        if let Some(on) = change {
            if current != if on { Value::Absent } else { Value::Target } {
                return Err("Preference changed during confirmation".into());
            }
            CFPreferencesSetValue(
                key.0,
                if on { expected } else { std::ptr::null() },
                app.0,
                kCFPreferencesCurrentUser,
                kCFPreferencesAnyHost,
            );
            if !sync() {
                return Err("Dock write could not be verified".into());
            }
        }
        Ok(current)
    }
}
impl Preferences for Dock {
    fn get(&self, i: usize) -> R<Value> {
        access("com.apple.dock", i, None)
    }
    fn set(&self, i: usize, on: bool) -> R<()> {
        if access("com.apple.dock", i, Some(on))? == Value::Managed {
            return Err("Managed preference".into());
        }
        Ok(())
    }
    fn reload(&self) -> R<()> {
        let name = crate::text("/usr/bin/id", &["-un"])?;
        crate::text("/usr/bin/killall", &["-e", "-u", name.trim(), "-c", "Dock"]).map(|_| ())
    }
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub ownership: [State; 2],
    pub reload_pending: bool,
}
impl Pair {
    pub fn active(&self) -> bool {
        self.ownership.iter().any(|x| *x != State::Free)
    }
    pub fn transact(
        &mut self,
        p: &impl Preferences,
        apply: bool,
        mut save: impl FnMut(&Pair) -> R<()>,
    ) -> R<String> {
        let mut vals = [p.get(0)?, p.get(1)?];
        for (i, v) in vals.iter().enumerate() {
            match self.ownership[i] {
                State::Writing if *v == Value::Target => {
                    return Err(format!(
                        "Interrupted D{} write. Ownership uncertain. Review manually.",
                        i + 1
                    ))
                }
                State::Writing if *v == Value::Absent => self.ownership[i] = State::Free,
                State::Removing if *v == Value::Absent => {
                    // Deletion completed before the previous journal save.
                    self.ownership[i] = State::Free;
                    self.reload_pending = true;
                }
                State::Removing | State::Writing if apply => {
                    return Err("Interrupted state. Review undo first.".into())
                }
                State::Writing => {
                    return Err("Unverified pending write. Preserve the current value.".into())
                }
                _ => {}
            }
        }
        save(self)?;
        if apply {
            if vals == [Value::Target; 2] {
                if self.reload_pending {
                    p.reload()?;
                    self.reload_pending = false;
                    save(self)?;
                }
                return Ok("Already satisfied. No new ownership.".into());
            }
            if vals != [Value::Absent; 2] || self.active() {
                return Err("Existing, changed or managed Dock pair preserved.".into());
            }
        }
        let mut changed = false;
        let mut conflict = false;
        for step in 0..2 {
            let i = if apply { step } else { 1 - step };
            if !apply {
                if self.ownership[i] == State::Free {
                    continue;
                }
                vals[i] = p.get(i)?;
                if vals[i] == Value::Managed {
                    conflict = true;
                    continue;
                }
                if vals[i] != Value::Target {
                    conflict |= vals[i] == Value::Custom;
                    self.ownership[i] = State::Free;
                    save(self)?;
                    continue;
                }
            }
            self.ownership[i] = if apply {
                State::Writing
            } else {
                State::Removing
            };
            save(self)?;
            let outcome = p.set(i, apply).and_then(|_| p.get(i));
            if outcome != Ok(if apply { Value::Target } else { Value::Absent }) {
                if apply
                    && i == 1
                    && self.ownership[0] == State::Owned
                    && p.get(0) == Ok(Value::Target)
                {
                    self.ownership[0] = State::Removing;
                    save(self)?;
                    p.set(0, false)?;
                    if p.get(0)? == Value::Absent {
                        self.ownership[0] = State::Free;
                        save(self)?;
                    }
                }
                return Err(format!(
                    "D{} could not be verified. Review status before retrying.",
                    i + 1
                ));
            }
            changed = true;
            self.ownership[i] = if apply { State::Owned } else { State::Free };
            self.reload_pending = true;
            save(self)?;
        }
        let retry_reload = self.reload_pending && !changed;
        if changed || self.reload_pending {
            p.reload()
                .map_err(|_| "Preferences saved. Dock reload pending. Retry or log in again.")?;
            self.reload_pending = false;
            save(self)?;
        }
        if conflict {
            return Err("Later edits or managed values preserved. Review status.".into());
        }
        Ok(if apply {
            "D1 and D2 verified"
        } else if changed {
            "Owned Dock changes restored"
        } else if retry_reload {
            "Pending Dock reload completed. No further preferences removed."
        } else {
            "No owned Dock changes to restore."
        }
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[derive(Default)]
    struct Fixture {
        slots: Cell<[Option<Value>; 2]>,
        restarts: Cell<usize>,
        fail_second: bool,
        fail_reload: bool,
    }
    impl Preferences for Fixture {
        fn get(&self, i: usize) -> R<Value> {
            Ok(self.slots.get()[i].unwrap_or(Value::Absent))
        }
        fn set(&self, i: usize, on: bool) -> R<()> {
            if i == 1 && self.fail_second {
                return Err("Injected failure".into());
            }
            let mut slots = self.slots.get();
            slots[i] = on.then_some(Value::Target);
            self.slots.set(slots);
            Ok(())
        }
        fn reload(&self) -> R<()> {
            self.restarts.set(self.restarts.get() + 1);
            if self.fail_reload {
                Err("Injected reload failure".into())
            } else {
                Ok(())
            }
        }
    }
    #[test]
    fn missing_ownership_never_claims_restoration() {
        for values in [[None; 2], [Some(Value::Target); 2]] {
            let f = Fixture::default();
            f.slots.set(values);
            let msg = Pair::default().transact(&f, false, |_| Ok(())).unwrap();
            assert_eq!(msg, "No owned Dock changes to restore.");
            assert_eq!(f.slots.get(), values);
            assert_eq!(f.restarts.get(), 0);
        }
    }
    #[test]
    fn recover_after_delete_before_journal_save() {
        let f = Fixture::default();
        let mut p = Pair {
            ownership: [State::Removing, State::Free],
            reload_pending: false,
        };
        let mut saved = Pair::default();
        let msg = p
            .transact(&f, false, |state| {
                saved = state.clone();
                Ok(())
            })
            .unwrap();
        assert!(msg.contains("reload completed"));
        assert!(!saved.active() && !saved.reload_pending);
        saved.transact(&f, false, |_| Ok(())).unwrap();
        assert_eq!(f.restarts.get(), 1);
    }
    #[test]
    fn roundtrip_and_preserve_later_edit() {
        let f = Fixture::default();
        let mut p = Pair::default();
        for _ in 0..2 {
            p.transact(&f, true, |_| Ok(())).unwrap();
        }
        assert_eq!(f.restarts.get(), 1);
        f.slots.set([Some(Value::Custom), Some(Value::Target)]);
        assert!(p.transact(&f, true, |_| Ok(())).is_err());
        assert!(p.transact(&f, false, |_| Ok(())).is_err());
        assert_eq!(f.slots.get(), [Some(Value::Custom), None]);
        p.transact(&f, false, |_| Ok(())).unwrap();
        assert_eq!(f.restarts.get(), 2);
    }
    #[test]
    fn protect_external_values() {
        for value in [Value::Custom, Value::Managed, Value::Target] {
            let f = Fixture::default();
            let mut p = Pair::default();
            f.slots.set([None, Some(value)]);
            assert!(p.transact(&f, true, |_| Ok(())).is_err());
            assert!(!p.active());
            assert_eq!(f.get(0).unwrap(), Value::Absent);
            f.slots.set([Some(Value::Target); 2]);
            p.transact(&f, true, |_| Ok(())).unwrap();
            p.transact(&f, false, |_| Ok(())).unwrap();
            assert_eq!(f.restarts.get(), 0);
        }
    }
    #[test]
    fn ambiguous_write_refused() {
        let f = Fixture::default();
        let mut p = Pair::default();
        let mut persisted = Pair::default();
        assert!(p
            .transact(&f, true, |next| {
                if next.ownership[0] == State::Owned {
                    return Err("Interrupted".into());
                }
                persisted = next.clone();
                Ok(())
            })
            .is_err());
        assert!(persisted.transact(&f, false, |_| Ok(())).is_err());
        assert_eq!(f.get(0).unwrap(), Value::Target);
    }
    #[test]
    fn compensate_and_reload() {
        let f = Fixture {
            fail_second: true,
            ..Default::default()
        };
        let mut p = Pair::default();
        assert!(p.transact(&f, true, |_| Ok(())).is_err());
        assert_eq!(f.slots.get(), [None; 2]);
        p.transact(&f, false, |_| Ok(())).unwrap();
        let f = Fixture {
            fail_reload: true,
            ..Default::default()
        };
        assert!(p.transact(&f, true, |_| Ok(())).is_err());
        assert!(p.reload_pending);
    }
    #[test]
    fn isolated_core_foundation_preferences() {
        let id = format!("org.m1air.fixture.{}", std::process::id());
        for i in 0..2 {
            assert_eq!(access(&id, i, None).unwrap(), Value::Absent);
            access(&id, i, Some(true)).unwrap();
            assert_eq!(access(&id, i, None).unwrap(), Value::Target);
            access(&id, i, Some(false)).unwrap();
            assert_eq!(access(&id, i, None).unwrap(), Value::Absent);
        }
    }
}
