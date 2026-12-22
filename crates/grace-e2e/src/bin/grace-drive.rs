//! `grace-drive`, the bench's hand on GPUI Grace's window (P6 plan, "How the bench drives GPUI Grace"). Windows only,
//! as the bench measures only there.
//!
//!   grace-drive locate <pid> <Role:Name>...   the controls' rectangles, as one JSON object, read through UI Automation
//!   grace-drive click <pid> <x> <y>           a real click at a point of the window, and the Unix ms it was sent
//!   grace-drive key <pid> <key>               a real key press to the window, and the Unix ms it was sent
//!   grace-drive wheel <pid> <x> <y> <notches> the mouse wheel turned at a point, down when negative, and the Unix ms
//!                                             the first notch was sent
//!   grace-drive ping <pid> <stop file>        how long the window's thread takes to answer: `pinging` once it does,
//!                                             then the longest answer in ms, once the stop file is there
//!
//! `locate` makes Grace an accessibility client's: its views then draw without their cache, so the bench runs it on
//! a start of its own that it never measures. The others never ask UI Automation: `click`, `key` and `wheel` send input
//! with `SendInput`, and `ping` sends the window `WM_NULL`, which it answers and does nothing for (ADR 0035).
use std::process::ExitCode;

/// What the bench asked for.
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
enum Command {
    Locate { pid: u32, controls: Vec<(String, String)> },
    Click { pid: u32, x: i32, y: i32 },
    Key { pid: u32, key: String },
    Wheel { pid: u32, x: i32, y: i32, notches: i32 },
    Ping { pid: u32, stop: std::path::PathBuf },
}

const USAGE: &str = "usage: grace-drive locate <pid> <Role:Name>... | click <pid> <x> <y> | key <pid> <key> | \
                     wheel <pid> <x> <y> <notches> | ping <pid> <stop file>";

fn parse(args: &[String]) -> Result<Command, String> {
    fn num<T: std::str::FromStr>(what: &str, s: Option<&String>) -> Result<T, String> {
        let s = s.ok_or(USAGE)?;
        s.parse().map_err(|_| format!("{what} is not a number: {s:?}"))
    }
    let pid = num("the pid", args.get(1))?;
    match args.first().map(String::as_str) {
        Some("locate") if args.len() > 2 => args[2..]
            .iter()
            .map(|c| {
                c.split_once(':')
                    .map(|(role, name)| (role.to_owned(), name.to_owned()))
                    .ok_or_else(|| format!("not Role:Name: {c:?}"))
            })
            .collect::<Result<_, _>>()
            .map(|controls| Command::Locate { pid, controls }),
        Some("click") if args.len() == 4 => Ok(Command::Click {
            pid,
            x: num("x", args.get(2))?,
            y: num("y", args.get(3))?,
        }),
        Some("key") if args.len() == 3 => Ok(Command::Key {
            pid,
            key: args[2].clone(),
        }),
        Some("wheel") if args.len() == 5 => Ok(Command::Wheel {
            pid,
            x: num("x", args.get(2))?,
            y: num("y", args.get(3))?,
            notches: num("the notches", args.get(4))?,
        }),
        Some("ping") if args.len() == 3 => Ok(Command::Ping {
            pid,
            stop: (&args[2]).into(),
        }),
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse(&args).and_then(run) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("grace-drive: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn run(_: Command) -> Result<String, String> {
    Err("drives a window on Windows only".into())
}

#[cfg(windows)]
use win::run;

#[cfg(windows)]
mod win {
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use grace_e2e::{Node, Rect};
    use windows::Win32::Foundation::{ERROR_TIMEOUT, HWND, LPARAM, POINT, WPARAM};
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput,
        VIRTUAL_KEY, VK_DOWN, VK_END, VK_ESCAPE, VK_F5, VK_F24, VK_HOME, VK_LEFT, VK_NEXT, VK_PRIOR, VK_RETURN,
        VK_RIGHT, VK_SPACE, VK_TAB, VK_UP,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GA_ROOT, GetAncestor, GetCursorPos, GetForegroundWindow, GetWindowThreadProcessId,
        IsWindowVisible, SMTO_NORMAL, SendMessageTimeoutW, SetCursorPos, SetForegroundWindow, WHEEL_DELTA, WM_NULL,
        WindowFromPoint,
    };
    use windows::core::BOOL;

    use super::Command;

    /// How long `locate` waits for the controls: the tree comes once the project's dry run is over.
    const LOCATE_WAIT: Duration = Duration::from_secs(120);
    /// The time between two notches of `wheel`, as the bench turns Electron Grace's (`bench/probes.mjs`).
    const NOTCH: Duration = Duration::from_millis(16);
    /// `ping` asks this long after each answer, as the P2 exit check did.
    const PING_EVERY: Duration = Duration::from_millis(5);
    /// A question not answered in this long counts as that long, and `ping` asks again.
    const PING_LIMIT_MS: u32 = 20_000;

    pub fn run(command: Command) -> Result<String, String> {
        // the same pixels as UI Automation's rectangles and `SetCursorPos`, on any screen and scale
        // SAFETY: a plain call; it fails only when the awareness is set already, which leaves it as it is
        let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        match command {
            Command::Locate { pid, controls } => locate(pid, &controls),
            Command::Click { pid, x, y } => at_point(pid, x, y, || {
                send(&[mouse(MOUSEEVENTF_LEFTDOWN, 0), mouse(MOUSEEVENTF_LEFTUP, 0)])
            }),
            Command::Wheel { pid, x, y, notches } => at_point(pid, x, y, || {
                let notch = [mouse(MOUSEEVENTF_WHEEL, notches.signum() * WHEEL_DELTA as i32)];
                let sent = send(&notch)?;
                for _ in 1..notches.unsigned_abs() {
                    std::thread::sleep(NOTCH);
                    send(&notch)?;
                }
                Ok(sent)
            }),
            Command::Ping { pid, stop } => ping(window(pid)?, &stop),
            Command::Key { pid, key } => {
                let vk = virtual_key(&key).ok_or_else(|| format!("no such key: {key:?}"))?;
                to_foreground(pid)?;
                send(&[keyboard(vk, false), keyboard(vk, true)])
            }
        }
    }

    /// Does `input` with the pointer at a point of the window, which comes to the foreground first.
    fn at_point(pid: u32, x: i32, y: i32, input: impl FnOnce() -> Result<String, String>) -> Result<String, String> {
        to_foreground(pid)?;
        // SAFETY: plain calls on a point and the handle they return
        if owner(unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) }) != pid {
            return Err(format!("({x}, {y}) is not on process {pid}'s window"));
        }
        let mut was = POINT::default();
        // SAFETY: plain calls; the first writes one POINT to the pointer it is given
        unsafe { GetCursorPos(&mut was) }.map_err(|e| e.to_string())?;
        unsafe { SetCursorPos(x, y) }.map_err(|e| e.to_string())?;
        let sent = input();
        // the pointer goes back where it was once Windows has taken the input at the point: left on the control, it
        // would hover it through the measured starts that follow
        std::thread::sleep(Duration::from_millis(100));
        // SAFETY: a plain call
        unsafe { SetCursorPos(was.x, was.y) }.map_err(|e| e.to_string())?;
        sent
    }

    /// The longest the window's thread takes to answer `WM_NULL`, in ms, from now until `stop` is there. It ends with
    /// an error once the window is gone, so a bench that died leaves no `ping` behind.
    fn ping(hwnd: HWND, stop: &std::path::Path) -> Result<String, String> {
        let mut longest = Duration::ZERO;
        let mut first = true;
        loop {
            let asked = Instant::now();
            // SAFETY: a plain call: the message carries nothing, and no answer is written anywhere
            let answer =
                unsafe { SendMessageTimeoutW(hwnd, WM_NULL, WPARAM(0), LPARAM(0), SMTO_NORMAL, PING_LIMIT_MS, None) };
            if answer.0 == 0 {
                let e = windows::core::Error::from_thread();
                if e.code() != ERROR_TIMEOUT.to_hresult() {
                    return Err(format!("the window is gone: {e}"));
                }
            }
            longest = longest.max(asked.elapsed());
            if std::mem::take(&mut first) {
                println!("pinging");
            }
            if stop.exists() {
                return Ok(format!("{:.0}", longest.as_secs_f64() * 1000.));
            }
            std::thread::sleep(PING_EVERY);
        }
    }

    /// The keys the bench presses, by the names it gives them.
    pub(super) fn virtual_key(name: &str) -> Option<VIRTUAL_KEY> {
        Some(match name {
            "Enter" => VK_RETURN,
            "Escape" => VK_ESCAPE,
            "Space" => VK_SPACE,
            "Tab" => VK_TAB,
            "Up" => VK_UP,
            "Down" => VK_DOWN,
            "Left" => VK_LEFT,
            "Right" => VK_RIGHT,
            "Home" => VK_HOME,
            "End" => VK_END,
            "PageUp" => VK_PRIOR,
            "PageDown" => VK_NEXT,
            "F5" => VK_F5,
            _ => return None,
        })
    }

    fn locate(pid: u32, controls: &[(String, String)]) -> Result<String, String> {
        let driver = grace_e2e::driver_for(pid)?;
        let until = Instant::now() + LOCATE_WAIT;
        loop {
            let tree = driver.tree();
            let found: Option<Vec<Rect>> = tree
                .as_ref()
                .ok()
                .and_then(|tree| controls.iter().map(|(role, name)| find(tree, role, name)).collect());
            if let Some(rects) = found {
                let out: serde_json::Map<String, serde_json::Value> = controls
                    .iter()
                    .zip(rects)
                    .map(|((role, name), r)| {
                        let rect = serde_json::json!({ "x": r.x, "y": r.y, "width": r.width, "height": r.height });
                        (format!("{role}:{name}"), rect)
                    })
                    .collect();
                return Ok(serde_json::Value::Object(out).to_string());
            }
            if Instant::now() > until {
                let tree = tree.map_or_else(|e| e, |t| t.dump());
                return Err(format!(
                    "not all of {controls:?} shown and enabled in {} s; the tree:\n{tree}",
                    LOCATE_WAIT.as_secs()
                ));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// The rectangle of the enabled control `role` (as `Role`'s name) and `name`, once it has one.
    fn find(tree: &Node, role: &str, name: &str) -> Option<Rect> {
        tree.all()
            .into_iter()
            .find(|n| n.name == name && format!("{:?}", n.role) == role && n.states.enabled)?
            .rect
            .filter(|r| r.width > 0 && r.height > 0)
    }

    fn owner(hwnd: HWND) -> u32 {
        let mut pid = 0;
        // SAFETY: the call writes one u32 to the pointer it is given
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        pid
    }

    /// The process's first visible top-level window.
    fn window(pid: u32) -> Result<HWND, String> {
        struct Search {
            pid: u32,
            found: Option<HWND>,
        }
        unsafe extern "system" fn each(hwnd: HWND, search: LPARAM) -> BOOL {
            // SAFETY: `search` is the `Search` below, alive across `EnumWindows`
            let search = unsafe { &mut *(search.0 as *mut Search) };
            if owner(hwnd) == search.pid && unsafe { IsWindowVisible(hwnd) }.as_bool() {
                search.found = Some(hwnd);
                return BOOL(0);
            }
            BOOL(1)
        }
        let mut search = Search { pid, found: None };
        // SAFETY: the callback reads `search` only while this call runs; it stops the walk, which reads as an error
        let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut search as *mut Search as isize)) };
        search
            .found
            .ok_or_else(|| format!("process {pid} has no visible window"))
    }

    /// Brings the window to the foreground, where input goes. Windows lets a process do it only after it sent input
    /// of late: a press of F24, which no window acts on, lifts that lock (`uia_driver::prepare`).
    fn to_foreground(pid: u32) -> Result<(), String> {
        let hwnd = window(pid)?;
        for _ in 0..5 {
            // SAFETY: plain calls on a window handle
            if unsafe { GetForegroundWindow() } == hwnd {
                return Ok(());
            }
            send(&[keyboard(VK_F24, false), keyboard(VK_F24, true)])?;
            let _ = unsafe { SetForegroundWindow(hwnd) };
            std::thread::sleep(Duration::from_millis(50));
        }
        Err(format!("process {pid}'s window does not come to the foreground"))
    }

    /// Sends `inputs` at once, and gives the time just before, in Unix ms: the probes' clock.
    fn send(inputs: &[INPUT]) -> Result<String, String> {
        let ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_millis();
        // SAFETY: the inputs live across the call, which reads them
        let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            return Err(format!(
                "SendInput sent {sent} of {} inputs: {}",
                inputs.len(),
                windows::core::Error::from_thread()
            ));
        }
        Ok(ms.to_string())
    }

    /// A mouse event; `wheel` is how far a wheel's turned, 0 for a button.
    fn mouse(flags: windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS, wheel: i32) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dwFlags: flags,
                    mouseData: wheel as u32,
                    ..Default::default()
                },
            },
        }
    }

    fn keyboard(vk: VIRTUAL_KEY, up: bool) -> INPUT {
        // the arrows and the keys above them, not the number pad's
        let extended = matches!(
            vk,
            VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT | VK_HOME | VK_END | VK_PRIOR | VK_NEXT
        );
        let mut flags = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
        if extended {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    dwFlags: flags,
                    ..Default::default()
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &[&str]) -> Vec<String> {
        s.iter().map(|a| (*a).to_owned()).collect()
    }

    #[test]
    fn reads_the_commands() {
        assert_eq!(
            parse(&args(&["locate", "42", "Button:Run all", "Tree:Tests"])),
            Ok(Command::Locate {
                pid: 42,
                controls: vec![("Button".into(), "Run all".into()), ("Tree".into(), "Tests".into())],
            })
        );
        assert_eq!(
            parse(&args(&["click", "42", "-1200", "300"])),
            Ok(Command::Click {
                pid: 42,
                x: -1200,
                y: 300
            })
        );
        assert_eq!(
            parse(&args(&["key", "42", "Enter"])),
            Ok(Command::Key {
                pid: 42,
                key: "Enter".into()
            })
        );
        assert_eq!(
            parse(&args(&["wheel", "42", "-1200", "300", "-60"])),
            Ok(Command::Wheel {
                pid: 42,
                x: -1200,
                y: 300,
                notches: -60
            })
        );
        assert_eq!(
            parse(&args(&["ping", "42", "C:/t/stop"])),
            Ok(Command::Ping {
                pid: 42,
                stop: "C:/t/stop".into()
            })
        );
    }

    #[test]
    fn refuses_anything_else() {
        for bad in [
            &[][..],
            &["locate", "42"],
            &["locate", "42", "Run all"],
            &["click", "42", "1"],
            &["click", "x", "1", "2"],
            &["key", "42"],
            &["wheel", "42", "1", "2"],
            &["wheel", "42", "1", "2", "down"],
            &["ping", "42"],
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad:?}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn knows_the_keys_it_names() {
        assert!(win::virtual_key("Enter").is_some());
        assert!(win::virtual_key("F5").is_some());
        assert!(win::virtual_key("enter").is_none());
    }
}
