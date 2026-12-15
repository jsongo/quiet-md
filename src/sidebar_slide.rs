//! The sidebar sliding open and shut (#583): with 外观 › 动画 on 丰富 only, and never when the system asks for
//! less motion; 克制, the default, shows and hides it at once. The page takes its new width in the first frame
//! and then glides to its place with the sidebar's edge, so a long document is laid out once, not every frame.

use crate::app::Workspace;
use gpui::Window;
use std::time::Duration;
use web_time::Instant;

const SLIDE: Duration = Duration::from_millis(180);

/// A slide under way: towards `open`, from `from` of the sidebar showing (a toggle half way turns round there).
#[derive(Clone, Copy)]
pub struct Slide { open: bool, from: f32, since: Instant }

impl Slide {
    /// How much of the sidebar shows (0 to 1) `t` after it began; None once it is there.
    fn out(&self, t: Duration) -> Option<f32> {
        if t >= SLIDE { return None }
        let k = t.as_secs_f32() / SLIDE.as_secs_f32();
        let e = 1. - (1. - k).powi(3);
        Some(self.from + (if self.open { 1. } else { 0. } - self.from) * e)
    }
}

/// Where the page and the sidebar are drawn from where they are laid out, `out` of `w` showing: closing, the
/// page has the whole window already and starts `w` to the right; opening, it starts where it was without it.
pub fn shift(open: bool, out: f32, w: f32) -> f32 { (w * (out - if open { 1. } else { 0. })).round() }

impl Workspace {
    /// The sidebar is about to be shown or hidden by hand (`set_sidebar`).
    pub(crate) fn begin_slide(&mut self, open: bool) {
        if open == self.sidebar_open { return }
        let now = Instant::now();
        let from = self.slide.and_then(|s| s.out(now - s.since)).unwrap_or(if open { 0. } else { 1. });
        self.slide = (crate::settings::motion_high() && !cfg!(mobile) && !reduce_motion()).then_some(Slide { open, from, since: now });
    }

    /// Each frame: how much of the sidebar shows while it slides; None at rest, in a phone-sized window (its drawer
    /// slides by itself) and when something else has shown or hidden it meanwhile.
    pub(crate) fn slide_out(&mut self, window: &mut Window) -> Option<f32> {
        let s = self.slide.filter(|s| s.open == self.sidebar_open && !self.drawer(window));
        let out = s.and_then(|s| s.out(s.since.elapsed()));
        if out.is_some() { window.request_animation_frame(); } else { self.slide = None; }
        out
    }
}

/// The system's 减弱动态效果 (macOS 辅助功能, Windows' 动画效果 turned off, a browser's prefers-reduced-motion).
/// Linux desktops have no one place for it: false there.
pub fn reduce_motion() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        use objc::runtime::{BOOL, Class, NO, Object};
        use objc::{msg_send, sel, sel_impl};
        let Some(c) = Class::get("NSWorkspace") else { return false };
        let ws: *mut Object = msg_send![c, sharedWorkspace];
        let on: BOOL = msg_send![ws, accessibilityDisplayShouldReduceMotion];
        on != NO
    }
    #[cfg(target_os = "windows")]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW};
        let mut on = windows::core::BOOL(1);
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok() && !on.as_bool()
    }
    #[cfg(target_family = "wasm")]
    { web_sys::window().and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten()).is_some_and(|m| m.matches()) }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_family = "wasm")))]
    crate::phone::system().reduce_motion
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slides_from_where_it_is_to_where_it_goes() {
        let at = |open, from, ms| Slide { open, from, since: Instant::now() }.out(Duration::from_millis(ms));
        assert_eq!((at(true, 0., 0), at(false, 1., 0)), (Some(0.), Some(1.)));
        // ends exactly there, with no frame after
        assert_eq!((at(true, 0., 180), at(false, 1., 5000)), (None, None));
        // only ever towards its end
        for open in [true, false] {
            let v: Vec<f32> = (0..18).map(|i| at(open, 0.4, i * 10).unwrap()).collect();
            assert_eq!(v[0], 0.4);
            assert!(v.windows(2).all(|p| if open { p[1] > p[0] } else { p[1] < p[0] }) && v.iter().all(|x| (0. ..=1.).contains(x)), "{v:?}");
        }
    }

    /// The first frame looks like the one before the toggle, the last like the one after: no jump at either end.
    #[test]
    fn the_page_starts_where_it_was() {
        let w = 280.;
        // opening: laid out at `w`, drawn at 0; closing: laid out at 0, drawn at `w`
        assert_eq!((w + shift(true, 0., w), shift(false, 1., w)), (0., w));
        assert_eq!((shift(true, 1., w), shift(false, 0., w)), (0., 0.));
        // turned round half way, the page stays where it is
        assert_eq!(w + shift(true, 0.5, w), shift(false, 0.5, w));
    }
}
