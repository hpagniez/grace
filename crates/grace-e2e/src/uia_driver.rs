//! The Windows backend: UI Automation, which GPUI's AccessKit adapter serves. Reads the raw view, so nothing the
//! app exposes is filtered out.
use std::time::{Duration, Instant};

use uiautomation::inputs::{Keyboard, Mouse};
use uiautomation::patterns::{
    UIExpandCollapsePattern, UIInvokePattern, UILegacyIAccessiblePattern, UIRangeValuePattern, UISelectionItemPattern,
    UITogglePattern, UIValuePattern,
};
use uiautomation::types::{ControlType, ExpandCollapseState, Point, ToggleState, UIProperty};
use uiautomation::{UIAutomation, UIElement, UITreeWalker};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_EXTENDED_FRAME_BOUNDS, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    CLR_INVALID, ClientToScreen, GetDC, GetMonitorInfoW, GetPixel, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromWindow, ReleaseDC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOT, GCLP_HICON, GetAncestor, GetClassLongPtrW, GetClientRect, GetForegroundWindow, WindowFromPoint,
};
use windows::core::BOOL;

use crate::{Driver, Key, Node, Rect, Result, Role, States};

/// Two reads of an element's place this far apart that agree mean it has stopped moving, as on Linux.
const REST: Duration = Duration::from_millis(100);
/// An element still moving after this long is not coming to rest.
const MOVING_LIMIT: Duration = Duration::from_secs(5);

pub struct UiaDriver {
    automation: UIAutomation,
    walker: UITreeWalker,
    pid: u32,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Before a launch: a key press, F24, which no window acts on. Windows lets a process take the foreground only if the
/// one that started it had input of late; without it the first Grace a test process starts may open behind another
/// window, take keys only once `to_foreground` forces it, and never tell UI Automation where its focus is (#301).
pub fn prepare() -> Result<()> {
    Keyboard::new().send_keys("{F24}").map_err(err)
}

impl UiaDriver {
    pub fn new(pid: u32) -> Result<Self> {
        let automation = UIAutomation::new().map_err(err)?;
        let walker = automation.get_raw_view_walker().map_err(err)?;
        Ok(Self {
            automation,
            walker,
            pid,
        })
    }

    /// The app's first top-level window: a child of the desktop that belongs to our process.
    fn window(&self) -> Result<UIElement> {
        let root = self.automation.get_root_element().map_err(err)?;
        for top in self.children(&root) {
            if top.get_process_id().ok() == Some(self.pid) {
                return Ok(top);
            }
        }
        Err(format!(
            "process {} has no window in the accessibility tree yet",
            self.pid
        ))
    }

    /// Brings the window to the foreground and checks that it has the focus. Windows' foreground lock can refuse a
    /// process that had no input of late, and `SetFocus` then still answers success while the keys would go to
    /// another window; a key press counts as input and lifts the lock, so the next try takes. The key is F24, which no
    /// window acts on: a tap of Alt, which this sent before, put a window that had the focus after all in its menu
    /// mode, and the Tabs after it never reached Grace's controls (#301). A window that has the focus already is left
    /// alone: `SetFocus` on it would move the focus to the window from the control that holds it.
    fn to_foreground(&self) -> Result<()> {
        let ours = || {
            let focused = self.automation.get_focused_element().ok();
            focused.and_then(|f| f.get_process_id().ok()) == Some(self.pid)
        };
        if ours() {
            return Ok(());
        }
        let window = self.window()?;
        for _ in 0..5 {
            window
                .set_focus()
                .map_err(|e| format!("cannot bring the window to the foreground: {e}"))?;
            if ours() {
                return Ok(());
            }
            Keyboard::new().send_keys("{F24}").map_err(err)?;
        }
        Err(format!("process {}'s window does not take the focus", self.pid))
    }

    fn children(&self, of: &UIElement) -> Vec<UIElement> {
        let mut out = Vec::new();
        let mut next = self.walker.get_first_child(of).ok();
        while let Some(e) = next {
            next = self.walker.get_next_sibling(&e).ok();
            out.push(e);
        }
        out
    }

    fn read(&self, e: &UIElement, path: Vec<usize>) -> Result<Node> {
        let value = e
            .get_pattern::<UIRangeValuePattern>()
            .ok()
            .and_then(|p| p.get_value().ok());
        let selected = e
            .get_pattern::<UISelectionItemPattern>()
            .ok()
            .and_then(|p| p.is_selected().ok());
        // a check box toggles; a radio button is a selection item that is selected when it is on
        let toggled = e
            .get_pattern::<UITogglePattern>()
            .ok()
            .and_then(|p| p.get_toggle_state().ok())
            .is_some_and(|t| t == ToggleState::On);
        let checked =
            toggled || (matches!(e.get_control_type(), Ok(ControlType::RadioButton)) && selected.unwrap_or(false));
        let expanded = e
            .get_pattern::<UIExpandCollapsePattern>()
            .ok()
            .and_then(|p| p.get_state().ok())
            .and_then(|s| match s {
                ExpandCollapseState::Expanded | ExpandCollapseState::PartiallyExpanded => Some(true),
                ExpandCollapseState::Collapsed => Some(false),
                _ => None,
            });
        // AccessKit gives a node's description as UI Automation's full description; the legacy description
        // (which UI Automation works out from MSAA, and does not always fill) and the help text stay as fallbacks
        let description = e
            .get_property_value(UIProperty::FullDescription)
            .ok()
            .and_then(|v| v.get_string().ok())
            .filter(|d| !d.is_empty())
            .or_else(|| {
                e.get_pattern::<UILegacyIAccessiblePattern>()
                    .ok()
                    .and_then(|p| p.get_description().ok())
                    .filter(|d| !d.is_empty())
            })
            .or_else(|| e.get_help_text().ok())
            .unwrap_or_default();
        // a text box's text, through the Value pattern a button or a check box does not have
        let text = matches!(
            e.get_control_type(),
            Ok(ControlType::Edit | ControlType::ComboBox | ControlType::Spinner)
        )
        .then(|| e.get_pattern::<UIValuePattern>().ok()?.get_value().ok())
        .flatten();
        let children = self
            .children(e)
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let mut at = path.clone();
                at.push(i);
                self.read(c, at)
            })
            .collect::<Result<Vec<_>>>()?;
        let rect = e.get_bounding_rectangle().ok().map(|r| Rect {
            x: r.get_left(),
            y: r.get_top(),
            width: r.get_width(),
            height: r.get_height(),
        });
        Ok(Node {
            role: node_role(e, !path.is_empty())?,
            name: e.get_name().unwrap_or_default(),
            description,
            value,
            text,
            states: States {
                enabled: e.is_enabled().unwrap_or(false),
                focusable: e.is_keyboard_focusable().unwrap_or(false),
                focused: e.has_keyboard_focus().unwrap_or(false),
                selected: selected.unwrap_or(false),
                checked,
                expanded,
            },
            rect,
            path,
            children,
        })
    }
}

impl Driver for UiaDriver {
    fn tree(&self) -> Result<Node> {
        let window = self.window()?;
        self.read(&window, vec![])
    }

    fn press(&self, node: &Node) -> Result<()> {
        let at = self.locate(node)?;
        let hwnd = self.hwnd()?;
        // a click brings its window to the foreground first: a dialog opened in a window that is not active never
        // gets the focus, and the keys after it went nowhere (#301)
        self.to_foreground()?;
        // as a click would: AccessKit gives Invoke to a button, Toggle to a check box, and neither to a button that
        // opens something (ExpandCollapse) or to a tree item; a tree item takes a click of the pointer on its centre
        if let Ok(invoke) = at.get_pattern::<UIInvokePattern>() {
            self.check_in_window(node, &at, hwnd)?;
            return invoke.invoke().map_err(err);
        }
        if let Ok(toggle) = at.get_pattern::<UITogglePattern>() {
            self.check_in_window(node, &at, hwnd)?;
            return toggle.toggle().map_err(err);
        }
        // a button that opens something takes the focus and Space, as from the keyboard: its centre can be under
        // another part of the window when its scroll area clips it (a step's log button below a long error)
        if node.role == Role::Button && at.get_pattern::<UIExpandCollapsePattern>().is_ok() {
            at.set_focus().map_err(err)?;
            return Keyboard::new().send_keys("{space}").map_err(err);
        }
        place_at_rest(node, &at)?;
        let (x, y) = self.check_in_window(node, &at, hwnd)?.centre();
        Mouse::new().click(&Point::new(x, y)).map_err(err)
    }

    fn hover(&self, node: &Node) -> Result<()> {
        let (x, y) = place_at_rest(node, &self.locate(node)?)?.centre();
        Mouse::new().move_to(&Point::new(x, y)).map_err(err)
    }

    /// To the app's window, brought to the foreground first: keys go to the foreground window, and a test that
    /// only pressed through the tree never made it so.
    fn key(&self, key: Key) -> Result<()> {
        self.to_foreground()?;
        Keyboard::new()
            .send_keys(match key {
                Key::Tab => "{tab}",
                Key::Escape => "{esc}",
                Key::Enter => "{enter}",
                Key::Space => "{space}",
                Key::Up => "{up}",
                Key::Down => "{down}",
                Key::Left => "{left}",
                Key::Right => "{right}",
                Key::Home => "{home}",
                Key::End => "{end}",
                Key::PageUp => "{pgup}",
                Key::PageDown => "{pgdn}",
                Key::CtrlEnter => "{ctrl}{enter}",
                Key::SelectAll => "{ctrl}a",
                Key::Backspace => "{backspace}",
                Key::ShiftEnter => "{shift}{enter}",
                Key::CtrlF => "{ctrl}f",
                Key::F8 => "{F8}",
                Key::ShiftF8 => "{shift}{F8}",
                Key::AltLeft => "{alt}{left}",
                Key::AltRight => "{alt}{right}",
                Key::F10 => "{F10}",
                Key::ShiftF10 => "{shift}{F10}",
            })
            .map_err(err)
    }

    fn click(&self, node: &Node) -> Result<()> {
        self.to_foreground()?;
        let (x, y) = place_at_rest(node, &self.locate(node)?)?.centre();
        Mouse::new().click(&Point::new(x, y)).map_err(err)
    }

    fn right_click(&self, node: &Node) -> Result<()> {
        self.to_foreground()?;
        let (x, y) = place_at_rest(node, &self.locate(node)?)?.centre();
        Mouse::new().right_click(&Point::new(x, y)).map_err(err)
    }

    fn type_text(&self, text: &str) -> Result<()> {
        self.to_foreground()?;
        Keyboard::new().send_text(text).map_err(err)
    }

    /// The window pattern's Close: `WM_CLOSE`, as the title bar's button sends.
    fn focus_report(&self) -> String {
        let describe = |e: &UIElement| {
            format!(
                "{:?} {:?} pid {:?} framework {:?}",
                e.get_control_type().ok(),
                e.get_name().ok(),
                e.get_process_id().ok(),
                e.get_framework_id().ok()
            )
        };
        let focused = self.automation.get_focused_element().map(|f| {
            let is_window = self
                .window()
                .ok()
                .and_then(|w| self.automation.compare_elements(&w, &f).ok());
            format!("{}, the window itself: {is_window:?}", describe(&f))
        });
        format!("UI Automation's focus: {focused:?} (our pid {})", self.pid)
    }

    fn close(&self) -> Result<()> {
        self.window()?
            .get_pattern::<uiautomation::patterns::UIWindowPattern>()
            .map_err(err)?
            .close()
            .map_err(err)
    }

    /// The window pattern's Transform: Windows moves and sizes the window itself, as a drag would.
    fn set_window_rect(&self, x: i32, y: i32, width: i32, height: i32) -> Result<()> {
        let transform = self
            .window()?
            .get_pattern::<uiautomation::patterns::UITransformPattern>()
            .map_err(err)?;
        transform.resize(f64::from(width), f64::from(height)).map_err(err)?;
        transform.move_to(f64::from(x), f64::from(y)).map_err(err)
    }

    fn show_window(&self, show: crate::Show) -> Result<()> {
        use uiautomation::types::WindowVisualState;
        let state = match show {
            crate::Show::Normal => WindowVisualState::Normal,
            crate::Show::Maximized => WindowVisualState::Maximized,
            crate::Show::Minimized => WindowVisualState::Minimized,
        };
        self.window()?
            .get_pattern::<uiautomation::patterns::UIWindowPattern>()
            .map_err(err)?
            .set_window_visual_state(state)
            .map_err(err)
    }

    fn dark_title_bar(&self) -> Result<Option<bool>> {
        let hwnd = self.hwnd()?;
        let mut dark = BOOL(0);
        // SAFETY: the call writes one BOOL to the pointer it is given, which lives across the call.
        unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &mut dark as *mut BOOL as *mut core::ffi::c_void,
                std::mem::size_of::<BOOL>() as u32,
            )
        }
        .map_err(err)?;
        Ok(Some(dark.as_bool()))
    }

    fn title_bar_colour(&self) -> Result<Option<u32>> {
        let hwnd = self.hwnd()?;
        let (frame, at) = title_bar_point(hwnd)?;
        // a point off the screen, or under another window, would read something else than the title bar
        // SAFETY: plain calls on a point and the handle they return
        let over = unsafe { GetAncestor(WindowFromPoint(at), GA_ROOT) };
        if over != hwnd {
            return Err(format!(
                "the title bar at ({}, {}) is off the screen or under another window; {}",
                at.x,
                at.y,
                frame_text(frame)
            ));
        }
        screen_colour(at).map(Some)
    }

    fn window_icon(&self) -> Result<Option<bool>> {
        let hwnd = self.hwnd()?;
        // SAFETY: a plain call on the window's handle
        Ok(Some(unsafe { GetClassLongPtrW(hwnd, GCLP_HICON) } != 0))
    }

    fn title_bar_report(&self) -> String {
        let Ok(hwnd) = self.hwnd() else {
            return "no window".into();
        };
        let Ok((frame, at)) = title_bar_point(hwnd) else {
            return "no frame".into();
        };
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: the call writes one MONITORINFO, its size set, to the pointer it is given
        let _ = unsafe { GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) };
        let m = info.rcMonitor;
        let colour = |p: POINT| match screen_colour(p) {
            Ok(c) => format!("#{c:06x}"),
            Err(e) => e,
        };
        // SAFETY: plain calls
        let (foreground, over) = unsafe {
            (
                GetForegroundWindow() == hwnd,
                GetAncestor(WindowFromPoint(at), GA_ROOT) == hwnd,
            )
        };
        let client = POINT {
            x: at.x,
            y: frame.top + 80,
        };
        format!(
            "{}; screen {},{} to {},{}; foreground {foreground}; on top at the title bar {over}; title bar ({}, {}) {}; \
             client ({}, {}) {}",
            frame_text(frame),
            m.left,
            m.top,
            m.right,
            m.bottom,
            at.x,
            at.y,
            colour(at),
            client.x,
            client.y,
            colour(client),
        )
    }
}

impl UiaDriver {
    /// The element the read `node` came from, found again by its path; an error if the path now leads to another.
    fn locate(&self, node: &Node) -> Result<UIElement> {
        let mut at = self.window()?;
        for &i in &node.path {
            at = self
                .children(&at)
                .into_iter()
                .nth(i)
                .ok_or_else(|| format!("{:?} is gone", node.path))?;
        }
        // the tree may have changed since the read, and the path then leads to another element
        node.check_found(
            &node_role(&at, !node.path.is_empty())?,
            &at.get_name().unwrap_or_default(),
        )?;
        Ok(at)
    }

    fn hwnd(&self) -> Result<HWND> {
        Ok(self.window()?.get_native_window_handle().map_err(err)?.into())
    }

    /// The element's place on the screen, once `Node::check_in_window` has found its centre in the window's client
    /// area, where a press reaches the app.
    fn check_in_window(&self, node: &Node, at: &UIElement, hwnd: HWND) -> Result<Rect> {
        let rect = place(node, at)?;
        let mut client = RECT::default();
        let mut origin = POINT::default();
        // SAFETY: each call writes to the one struct it is given, which lives across it
        let mapped = unsafe {
            GetClientRect(hwnd, &mut client).map_err(err)?;
            ClientToScreen(hwnd, &mut origin).as_bool()
        };
        if !mapped {
            return Err("the window's client area has no place on the screen".into());
        }
        let window = Rect {
            x: origin.x,
            y: origin.y,
            width: client.right - client.left,
            height: client.bottom - client.top,
        };
        node.check_in_window(rect, window)?;
        Ok(rect)
    }
}

/// Where the element is now, on the screen.
fn place(node: &Node, at: &UIElement) -> Result<Rect> {
    let r = at
        .get_bounding_rectangle()
        .map_err(|e| format!("{:?} {:?}: {e}", node.role, node.name))?;
    Ok(Rect {
        x: r.get_left(),
        y: r.get_top(),
        width: r.get_width(),
        height: r.get_height(),
    })
}

/// Where the element is once it has stopped moving: two reads `REST` apart agree. A GPUI Kit dialog slides down into
/// place over 250 ms as it opens and the tree follows it, while the pointer glides for up to 500 ms before it clicks:
/// a place read during the slide is above the element by then (#461).
// shortcut: a frame that stalls longer than `REST` mid-move reads as rest; sample the frame cadence if a click misses
fn place_at_rest(node: &Node, at: &UIElement) -> Result<Rect> {
    let start = Instant::now();
    let mut last = place(node, at)?;
    loop {
        std::thread::sleep(REST);
        let now = place(node, at)?;
        if now == last {
            return Ok(now);
        }
        if start.elapsed() > MOVING_LIMIT {
            return Err(format!(
                "{:?} {:?} was still moving after {} ms, last at {now:?}",
                node.role,
                node.name,
                MOVING_LIMIT.as_millis()
            ));
        }
        last = now;
    }
}

/// The window's visible frame (`DWMWA_EXTENDED_FRAME_BOUNDS`, without the invisible resize border), and where its
/// title bar is read: the middle of its width, 8 px below its top edge, clear of the icon, the title and the buttons.
fn title_bar_point(hwnd: HWND) -> Result<(RECT, POINT)> {
    let mut frame = RECT::default();
    // SAFETY: the call writes one RECT to the pointer it is given, which lives across the call
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut frame as *mut RECT as *mut core::ffi::c_void,
            std::mem::size_of::<RECT>() as u32,
        )
    }
    .map_err(err)?;
    Ok((
        frame,
        POINT {
            x: (frame.left + frame.right) / 2,
            y: frame.top + 8,
        },
    ))
}

fn frame_text(frame: RECT) -> String {
    format!(
        "window frame {},{} to {},{}",
        frame.left, frame.top, frame.right, frame.bottom
    )
}

/// The colour the screen shows at a point, as `0xrrggbb`; an error where Windows cannot read it (`CLR_INVALID`,
/// which would otherwise read as white).
fn screen_colour(at: POINT) -> Result<u32> {
    // SAFETY: the screen's device context, released at once
    let colour = unsafe {
        let dc = GetDC(None);
        let colour = GetPixel(dc, at.x, at.y);
        ReleaseDC(None, dc);
        colour.0
    };
    if colour == CLR_INVALID {
        return Err(format!("the screen cannot be read at ({}, {})", at.x, at.y));
    }
    // COLORREF is 0x00bbggrr
    Ok(((colour & 0xff) << 16) | (colour & 0xff00) | ((colour >> 16) & 0xff))
}

/// An element's role. AccessKit gives a dialog UI Automation's Window type, as Chromium does: one inside the window
/// (`inside`) is a dialog.
fn node_role(e: &UIElement, inside: bool) -> Result<Role> {
    Ok(match role(e.get_control_type().map_err(err)?) {
        Role::Window if inside => Role::Dialog,
        r => r,
    })
}

/// UI Automation's control types to the driver's roles.
fn role(t: ControlType) -> Role {
    match t {
        ControlType::Window => Role::Window,
        ControlType::Pane | ControlType::Group | ControlType::Custom => Role::Group,
        ControlType::Button | ControlType::SplitButton => Role::Button,
        ControlType::CheckBox => Role::CheckBox,
        ControlType::RadioButton => Role::RadioButton,
        ControlType::Edit => Role::Entry,
        ControlType::ComboBox => Role::ComboBox,
        ControlType::Spinner => Role::SpinButton,
        ControlType::Slider => Role::Slider,
        ControlType::TabItem => Role::Tab,
        ControlType::Tab => Role::TabList,
        ControlType::Tree => Role::Tree,
        ControlType::TreeItem => Role::TreeItem,
        ControlType::List => Role::List,
        ControlType::ListItem | ControlType::DataItem => Role::ListItem,
        ControlType::Hyperlink => Role::Link,
        ControlType::MenuItem => Role::MenuItem,
        ControlType::StatusBar => Role::Status,
        ControlType::ProgressBar => Role::ProgressBar,
        ControlType::Image => Role::Image,
        ControlType::Text => Role::Text,
        ControlType::ToolTip => Role::Tooltip,
        other => Role::Other(format!("{other:?}")),
    }
}
