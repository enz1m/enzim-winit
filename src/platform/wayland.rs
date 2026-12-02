// Modified by enzUI contributors. See FORK.md.
//! # Wayland
//!
//! **Note:** Windows don't appear on Wayland until you draw/present to them.
//!
//! By default, Winit loads system libraries using `dlopen`. This can be
//! disabled by disabling the `"wayland-dlopen"` cargo feature.
//!
//! ## Client-side decorations
//!
//! Winit provides client-side decorations by default, but the behaviour can
//! be controlled with the following feature flags:
//!
//! * `wayland-csd-adwaita` (default).
//! * `wayland-csd-adwaita-crossfont`.
//! * `wayland-csd-adwaita-notitle`.

use std::ffi::c_void;
use std::ptr::NonNull;

use crate::event_loop::{ActiveEventLoop, EventLoop, EventLoopBuilder};
use crate::monitor::MonitorHandle;
use crate::window::{Window, WindowAttributes};

pub use crate::window::Theme;

/// Additional methods on [`ActiveEventLoop`] that are specific to Wayland.
pub trait ActiveEventLoopExtWayland {
    /// True if the [`ActiveEventLoop`] uses Wayland.
    fn is_wayland(&self) -> bool;
}

impl ActiveEventLoopExtWayland for ActiveEventLoop {
    #[inline]
    fn is_wayland(&self) -> bool {
        self.p.is_wayland()
    }
}

/// Additional methods on [`EventLoop`] that are specific to Wayland.
pub trait EventLoopExtWayland {
    /// True if the [`EventLoop`] uses Wayland.
    fn is_wayland(&self) -> bool;
}

impl<T: 'static> EventLoopExtWayland for EventLoop<T> {
    #[inline]
    fn is_wayland(&self) -> bool {
        self.event_loop.is_wayland()
    }
}

/// Additional methods on [`EventLoopBuilder`] that are specific to Wayland.
pub trait EventLoopBuilderExtWayland {
    /// Force using Wayland.
    fn with_wayland(&mut self) -> &mut Self;

    /// Whether to allow the event loop to be created off of the main thread.
    ///
    /// By default, the window is only allowed to be created on the main
    /// thread, to make platform compatibility easier.
    fn with_any_thread(&mut self, any_thread: bool) -> &mut Self;
}

impl<T> EventLoopBuilderExtWayland for EventLoopBuilder<T> {
    #[inline]
    fn with_wayland(&mut self) -> &mut Self {
        self.platform_specific.forced_backend = Some(crate::platform_impl::Backend::Wayland);
        self
    }

    #[inline]
    fn with_any_thread(&mut self, any_thread: bool) -> &mut Self {
        self.platform_specific.any_thread = any_thread;
        self
    }
}

/// The Wayland objects and identity needed to export an XDG portal parent.
///
/// The identity belongs to one surface and survives numeric object ID reuse.
pub type WaylandParentObjects =
    (crate::platform_impl::wayland::Connection, crate::platform_impl::wayland::WlSurface, u64);

/// Additional methods on [`Window`] that are specific to Wayland.
pub trait WindowExtWayland {
    /// Queues an opaque `xdg_toplevel_tag` on this window's own toplevel.
    ///
    /// Returns false for X11, an unavailable protocol, or tags outside 1–128
    /// ASCII alphanumerics and `._:-`. The compositor processes the request
    /// asynchronously; no roundtrip or additional connection is opened.
    fn set_toplevel_tag(&self, tag: &str) -> bool;

    /// Clones the window's Wayland objects for exporting a portal parent.
    ///
    /// Returns `None` on X11. Destroying the window destroys the surface even
    /// if a clone of its proxy still exists.
    fn wayland_parent_objects(&self) -> Option<WaylandParentObjects>;

    /// Returns `xdg_toplevel` of the window or [`None`] if the window is X11 window.
    fn xdg_toplevel(&self) -> Option<NonNull<c_void>>;

    /// The window's own `xdg_toplevel` proxy, cloned, for protocols that name
    /// the window (such as `xdg_toplevel_drag_v1`); `None` for a window that is
    /// not a Wayland toplevel.
    fn wayland_toplevel(&self) -> Option<WaylandToplevel>;

    /// Returns the session ID to persist for the next launch, once the
    /// compositor creates or restores it. See [`WindowAttributesExtWayland::with_session`].
    fn wayland_session_id(&self) -> Option<String>;

    /// Sets or clears the window shadow. Ignored on X11 and for popups.
    fn set_window_shadow(&self, shadow: Option<WindowShadow>);
}

/// Drop shadow for a window with an application-drawn frame.
///
/// The shadow sits outside the window geometry. A narrow edge band accepts
/// resize presses while the rest passes input through. Tiled edges and
/// maximized or fullscreen windows cast no shadow on the affected edges.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowShadow {
    /// The window's corner radius in logical pixels, which the shadow
    /// follows.
    pub corner_radius: f32,
    /// The layers while the window is active, drawn first to last.
    pub active: Vec<ShadowLayer>,
    /// The layers while another window is active.
    pub inactive: Vec<ShadowLayer>,
    /// How far past each edge, in logical pixels, a press resizes the
    /// window; capped by the shadow's own width on that side.
    pub resize_border: f32,
}

/// One layer of a [`WindowShadow`], with CSS `box-shadow` meaning: the
/// window's rounded outline moved by `offset`, grown by `spread` and blurred
/// by `blur`, all in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowLayer {
    /// Straight (not premultiplied) sRGB red, green, blue and alpha, 0 to 1.
    pub color: [f32; 4],
    /// Horizontal and vertical offset.
    pub offset: (f32, f32),
    /// Blur radius; the edge fades over about this distance.
    pub blur: f32,
    /// How far the outline grows before blurring.
    pub spread: f32,
}

/// A window's `xdg_toplevel` proxy on its own connection.
pub type WaylandToplevel =
    sctk::reexports::protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

impl WindowExtWayland for Window {
    #[inline]
    fn xdg_toplevel(&self) -> Option<NonNull<c_void>> {
        #[allow(clippy::single_match)]
        match &self.window {
            #[cfg(x11_platform)]
            crate::platform_impl::Window::X(_) => None,
            #[cfg(wayland_platform)]
            crate::platform_impl::Window::Wayland(window) => window.xdg_toplevel(),
        }
    }

    fn set_toplevel_tag(&self, tag: &str) -> bool {
        self.window.set_toplevel_tag(tag)
    }

    #[inline]
    fn wayland_parent_objects(&self) -> Option<WaylandParentObjects> {
        self.window.wayland_parent_objects()
    }

    #[inline]
    fn wayland_toplevel(&self) -> Option<WaylandToplevel> {
        self.window.wayland_toplevel()
    }

    #[inline]
    fn set_window_shadow(&self, shadow: Option<WindowShadow>) {
        self.window.set_window_shadow(shadow)
    }

    #[inline]
    fn wayland_session_id(&self) -> Option<String> {
        self.window.wayland_session_id()
    }
}

/// Additional methods on [`WindowAttributes`] that are specific to Wayland.
pub trait WindowAttributesExtWayland {
    /// Build window with the given name.
    ///
    /// The `general` name sets an application ID, which should match the `.desktop`
    /// file distributed with your program. The `instance` is a `no-op`.
    ///
    /// For details about application ID conventions, see the
    /// [Desktop Entry Spec](https://specifications.freedesktop.org/desktop-entry-spec/desktop-entry-spec-latest.html#desktop-file-id)
    fn with_name(self, general: impl Into<String>, instance: impl Into<String>) -> Self;

    /// Creates an `xdg_popup` without title or decorations.
    ///
    /// Pointer events use the popup's own window ID and coordinates.
    /// [`WindowEvent::Moved`](crate::event::WindowEvent::Moved) reports its position
    /// relative to the parent after constraints, and
    /// [`WindowEvent::CloseRequested`](crate::event::WindowEvent::CloseRequested)
    /// reports compositor dismissal. Ignored on X11.
    fn with_popup(self, popup: PopupAttributes) -> Self;

    /// Sets a transient parent and requests the specified modality.
    /// Wayland modality requires `xdg_wm_dialog_v1`.
    fn with_transient_parent(self, parent: crate::window::WindowId, modal: bool) -> Self;

    /// Asks Wayland to decorate the window and leaves drawing to the
    /// application if the compositor declines. On X11, suppresses window
    /// manager decorations.
    fn with_app_drawn_decorations(self, app_drawn: bool) -> Self;

    /// Restores placement via `xdg_session_manager_v1`.
    ///
    /// Provide a saved [`WindowExtWayland::wayland_session_id`] or `None` to
    /// start a new session. Toplevel names must be unique among live windows.
    /// The first participating window selects the process's session.
    fn with_session(self, session_id: Option<String>, toplevel: impl Into<String>) -> Self;

    /// Sets the shadow for the initial frame. See [`WindowExtWayland::set_window_shadow`].
    fn with_window_shadow(self, shadow: Option<WindowShadow>) -> Self;
}

impl WindowAttributesExtWayland for WindowAttributes {
    #[inline]
    fn with_name(mut self, general: impl Into<String>, instance: impl Into<String>) -> Self {
        self.platform_specific.name =
            Some(crate::platform_impl::ApplicationName::new(general.into(), instance.into()));
        self
    }

    #[inline]
    fn with_popup(mut self, popup: PopupAttributes) -> Self {
        self.platform_specific.popup = Some(popup);
        self
    }

    #[inline]
    fn with_app_drawn_decorations(mut self, app_drawn: bool) -> Self {
        self.platform_specific.app_drawn_decorations = app_drawn;
        self
    }

    #[inline]
    fn with_session(mut self, session_id: Option<String>, toplevel: impl Into<String>) -> Self {
        self.platform_specific.session = Some((session_id, toplevel.into()));
        self
    }

    #[inline]
    fn with_transient_parent(mut self, parent: crate::window::WindowId, modal: bool) -> Self {
        self.platform_specific.transient_parent = Some((parent, modal));
        self
    }

    #[inline]
    fn with_window_shadow(mut self, shadow: Option<WindowShadow>) -> Self {
        self.platform_specific.window_shadow = shadow;
        self
    }
}

/// Where an `xdg_popup` goes, in its parent's logical coordinates.
///
/// The positioner rule: take `anchor_rect`, pick the point `anchor` names on
/// it, add `offset`, and grow the popup away from that point in the
/// direction of `gravity`. When that would put it off screen, the compositor
/// applies `constraint_adjustment`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupAttributes {
    /// The window this popup belongs to.
    pub parent: crate::window::WindowId,
    /// The rectangle the popup is placed against: x, y, width, height.
    pub anchor_rect: (i32, i32, i32, i32),
    /// The popup's size: width, height.
    pub size: (i32, i32),
    /// The point on `anchor_rect` the popup is placed against.
    pub anchor: PopupEdge,
    /// The direction the popup grows from that point.
    pub gravity: PopupEdge,
    /// Added to the anchor point.
    pub offset: (i32, i32),
    /// What the compositor may do when the popup does not fit on screen.
    pub constraint_adjustment: PopupConstraint,
    /// Requests keyboard focus and outside-click dismissal. Requires a
    /// parent press or key within one second and no existing sibling grab.
    pub grab: bool,
}

/// An edge or corner of a rectangle, for [`PopupAttributes`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopupEdge {
    /// The centre.
    #[default]
    None,
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    BottomLeft,
    TopRight,
    BottomRight,
}

/// Ways the compositor may adjust a popup that does not fit on screen, as
/// `xdg_positioner.constraint_adjustment` bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PopupConstraint(pub u32);

impl PopupConstraint {
    /// Keep the popup where asked, even partly off screen.
    pub const NONE: Self = Self(0);
    /// Slide horizontally until it fits.
    pub const SLIDE_X: Self = Self(1);
    /// Slide vertically until it fits.
    pub const SLIDE_Y: Self = Self(2);
    /// Mirror the anchor and gravity horizontally.
    pub const FLIP_X: Self = Self(4);
    /// Mirror the anchor and gravity vertically.
    pub const FLIP_Y: Self = Self(8);
    /// Shrink horizontally.
    pub const RESIZE_X: Self = Self(16);
    /// Shrink vertically.
    pub const RESIZE_Y: Self = Self(32);

    /// Both adjustments.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// Additional methods on `MonitorHandle` that are specific to Wayland.
pub trait MonitorHandleExtWayland {
    /// Returns the inner identifier of the monitor.
    fn native_id(&self) -> u32;
}

impl MonitorHandleExtWayland for MonitorHandle {
    #[inline]
    fn native_id(&self) -> u32 {
        self.inner.native_identifier()
    }
}
