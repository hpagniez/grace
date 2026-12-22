//! The `Grace` entity: the runner and the window's state, in one process (migration guide, Architecture).
//!
//! Electron Grace's renderer called main over IPC (`src/shared/ipc.ts`) and main answered with `AppEvent`s. Here the
//! views call `Grace`'s methods; each runs the runner's blocking call on GPUI's background executor, and the runner's
//! events come back on a channel that one foreground task waits on. That task applies every event queued behind the
//! first as one batch (`batch.ts`'s tick, #123) and notifies the views once. While no event comes it waits on the
//! channel, so nothing wakes while Grace is idle (ADR 0030).
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, AppContext as _, Context, Entity, Task};
use grace_core::model::env::{ImportResult, PropertiesEdit};
use grace_core::model::events::{AppEvent, DebugCommand, FileStep};
use grace_core::model::tags::FilterState;
use grace_core::model::updates::{UpdateProgress, UpdateView};
use grace_core::model::version::Version;
use grace_core::runner::{Runner, RunnerOptions};
use grace_core::state::AppState;
use grace_core::updates::SettingsPatch;

use crate::probe;
use crate::seams::Seams;

/// What the window asks of the runner: `grace_core::runner::Runner`'s calls that the views make. A trait, so view
/// tests run on a fake (guide R6.2). Every method blocks; `Grace` calls them off the UI thread.
pub trait Backend: Send + Sync + 'static {
    /// Opens a folder the person picked; true if it is now the open project.
    fn open(&self, root: &str) -> std::io::Result<bool>;
    fn open_recent(&self, root: &str) -> std::io::Result<()>;
    /// Opens a folder the empty tree offered, relative to the open project (SO-07).
    fn open_subfolder(&self, folder: &str) -> std::io::Result<()>;
    fn remove_recent(&self, root: &str);
    /// Checks the saved recent folders and sends them.
    fn send_recent(&self);
    fn close(&self);
    /// Cancels a run and waits for Java to end: before Grace quits (WS-09).
    fn dispose(&self);
    /// What is open or opening now, as events.
    fn replay(&self) -> Vec<AppEvent>;
    /// Lists the open project's tests again.
    fn refresh(&self) -> std::io::Result<()>;
    /// Turns watch mode on or off; the runner sends the choice in force.
    fn set_watch(&self, on: bool);
    /// Builds the open project's Java code with its own build tool, then lists the tests again.
    fn build(&self) -> std::io::Result<()>;
    /// Runs the tests under a node: the tree's root for Run all.
    fn run(&self, key: &str) -> std::io::Result<()>;
    /// Runs the tests under a node with the step debugger (step debugger R2).
    fn debug(&self, key: &str) -> std::io::Result<()>;
    /// Pause, continue or step in the debug run going on; nothing with none.
    fn debug_command(&self, command: DebugCommand);
    /// Runs a listed run again on its environment and filter (RH-06).
    fn rerun(&self, id: &str) -> std::io::Result<()>;
    /// Runs again the tests that failed in a listed run.
    fn rerun_failed(&self, id: &str) -> std::io::Result<()>;
    /// Deletes the open project's run folders; the runner sends the empty history back.
    fn clear_history(&self);
    fn cancel(&self);
    /// Sets the open project's tag filter; the runner sends it back as an event.
    fn set_filter(&self, filter: FilterState);
    /// Sets the open project's environment, `None` for none; the runner sends the one in force back.
    fn set_env(&self, name: Option<&str>) -> std::io::Result<()>;
    /// Sets the open project's thread count as the box holds it; the runner checks it and sends the count in force.
    fn set_threads(&self, n: &serde_json::Value);
    /// Applies the Properties dialog's edit; true once applied, false after a notice if refused.
    fn save_properties(&self, edit: &PropertiesEdit) -> bool;
    /// The last run's HTML report, if it is there.
    fn report_path(&self) -> Option<PathBuf>;
    /// The HTML report of a listed run, if it has one. Never takes a path (history R4).
    fn run_report_path(&self, id: &str) -> Option<PathBuf>;
    /// The folder and proposed zip name of a listed run's report, if it has one (export spec R2).
    fn export_source(&self, id: &str) -> Option<grace_core::runner::ExportSource>;
    /// A tree path or an absolute path as a file of the open project that Open in VS Code may open (OE-05, OE-06).
    fn editor_file(&self, file: &str) -> Option<PathBuf>;
    /// A test's steps as its feature file has them, before any run (step debugger R4.1).
    fn steps(&self, key: &str) -> Option<Vec<FileStep>>;
    /// Adds or removes a breakpoint; the runner sends the whole set back.
    fn toggle_breakpoint(&self, file: &str, line: u32);
    /// The trend of the node `key` (the whole tree when None) over the stored runs of the environment picked now.
    fn trend(&self, key: Option<&str>) -> Vec<grace_core::model::trends::TrendPoint>;

    // The updater's calls, `ipc.ts`'s. A backend with no updater (Linux, a test) does nothing.

    /// The start of the updater (`main.ts`), once the last project is reopened: the last switch's result, the startup
    /// check, then auto-update or the modal. Blocks as long as an auto-update's wait and its install.
    fn start_updates(&self) {}

    /// What the updater holds now; `None` with no updater.
    fn updates(&self) -> Option<UpdateView> {
        None
    }
    /// The install's step or failure shown now.
    fn update_progress(&self) -> Option<UpdateProgress> {
        None
    }
    /// Checks for releases; the updater sends what it found.
    fn check_updates(&self) {}
    fn set_update_settings(&self, _patch: SettingsPatch) {}
    fn skip_update(&self, _version: Version) {}
    /// Opens the version's release page.
    fn whats_new(&self, _version: Version) {}
    /// Installs a version; lasts as long as the install, so it is never queued before a run.
    fn install_update(&self, _version: Version, _use_saved_data: bool) {}
    /// Stops the install under way, or closes a failed one's message.
    fn cancel_update(&self) {}
}

impl Backend for Runner {
    fn open(&self, root: &str) -> std::io::Result<bool> {
        Runner::open(self, root)
    }
    fn open_recent(&self, root: &str) -> std::io::Result<()> {
        Runner::open_recent(self, root)
    }
    fn open_subfolder(&self, folder: &str) -> std::io::Result<()> {
        Runner::open_subfolder(self, folder)
    }
    fn remove_recent(&self, root: &str) {
        Runner::remove_recent(self, root)
    }
    fn send_recent(&self) {
        Runner::send_recent(self)
    }
    fn close(&self) {
        Runner::close(self)
    }
    fn dispose(&self) {
        Runner::dispose(self)
    }
    fn replay(&self) -> Vec<AppEvent> {
        Runner::replay(self)
    }
    fn refresh(&self) -> std::io::Result<()> {
        Runner::refresh(self)
    }
    fn set_watch(&self, on: bool) {
        Runner::set_watch(self, on)
    }
    fn build(&self) -> std::io::Result<()> {
        Runner::build(self)
    }
    fn run(&self, key: &str) -> std::io::Result<()> {
        Runner::run(self, key)
    }
    fn debug(&self, key: &str) -> std::io::Result<()> {
        Runner::debug(self, key)
    }
    fn debug_command(&self, command: DebugCommand) {
        Runner::debug_command(self, command)
    }
    fn rerun(&self, id: &str) -> std::io::Result<()> {
        Runner::rerun(self, id)
    }
    fn rerun_failed(&self, id: &str) -> std::io::Result<()> {
        Runner::rerun_failed(self, id)
    }
    fn clear_history(&self) {
        Runner::clear_history(self)
    }
    fn cancel(&self) {
        Runner::cancel(self)
    }
    fn set_filter(&self, filter: FilterState) {
        Runner::set_filter(self, filter)
    }
    fn set_env(&self, name: Option<&str>) -> std::io::Result<()> {
        Runner::set_env(self, name)
    }
    fn set_threads(&self, n: &serde_json::Value) {
        Runner::set_threads(self, n)
    }
    fn save_properties(&self, edit: &PropertiesEdit) -> bool {
        Runner::save_properties(self, edit)
    }
    fn report_path(&self) -> Option<PathBuf> {
        Runner::report_path(self)
    }
    fn run_report_path(&self, id: &str) -> Option<PathBuf> {
        Runner::run_report_path(self, id)
    }
    fn export_source(&self, id: &str) -> Option<grace_core::runner::ExportSource> {
        Runner::export_source(self, id)
    }
    fn editor_file(&self, file: &str) -> Option<PathBuf> {
        Runner::editor_file(self, file)
    }
    fn steps(&self, key: &str) -> Option<Vec<FileStep>> {
        Runner::steps(self, key)
    }
    fn toggle_breakpoint(&self, file: &str, line: u32) {
        Runner::toggle_breakpoint(self, file, line)
    }
    fn trend(&self, key: Option<&str>) -> Vec<grace_core::model::trends::TrendPoint> {
        Runner::trend(self, key)
    }
    fn start_updates(&self) {
        if let Some(updater) = self.updater() {
            updater.startup(grace_core::updates::startup::take_result(self.data_dir()));
        }
    }
    fn updates(&self) -> Option<UpdateView> {
        self.updater().map(grace_core::updates::Updater::view)
    }
    fn update_progress(&self) -> Option<UpdateProgress> {
        self.updater().and_then(grace_core::updates::Updater::progress)
    }
    fn check_updates(&self) {
        if let Some(u) = self.updater() {
            u.check();
        }
    }
    fn set_update_settings(&self, patch: SettingsPatch) {
        if let Some(u) = self.updater() {
            u.set_settings(patch);
        }
    }
    fn skip_update(&self, version: Version) {
        if let Some(u) = self.updater() {
            u.skip(version);
        }
    }
    fn whats_new(&self, version: Version) {
        if let Some(u) = self.updater() {
            u.whats_new(version);
        }
    }
    fn install_update(&self, version: Version, use_saved_data: bool) {
        if let Some(u) = self.updater() {
            u.install(version, use_saved_data);
        }
    }
    fn cancel_update(&self) {
        if let Some(u) = self.updater() {
            u.cancel();
        }
    }
}

/// The sending end the runner's `emit` holds.
pub type Events = async_channel::Sender<AppEvent>;

/// A channel for the runner's events: give the sender to the runner's `emit`, the receiver to [`Grace::new`].
pub fn events() -> (Events, async_channel::Receiver<AppEvent>) {
    async_channel::unbounded()
}

/// The runner, the window's state and the platform seams.
pub struct Grace {
    /// Shared with the views as they draw, so a redraw copies no state; an event copies it only while a view still
    /// holds the old one, which none does between frames.
    pub state: Rc<AppState>,
    backend: Arc<dyn Backend>,
    pub seams: Arc<dyn Seams>,
    data_dir: PathBuf,
    /// Closed once the last call sent to the runner has done what the next must wait for (`Grace::background`).
    order: async_channel::Receiver<()>,
    _events: Task<()>,
}

/// What a call to the runner holds back until it is done, for the calls sent after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Order {
    /// A quick call, such as a setting: the calls after it wait for its end, so a run after a new thread count uses it.
    End,
    /// A call that lasts, such as a run or a discovery: the calls after it wait only for its start, so they are not
    /// held for the whole run (the runner refuses what a run forbids).
    Start,
}

impl Grace {
    /// Starts applying the runner's events as they come.
    pub fn new(
        backend: Arc<dyn Backend>,
        seams: Arc<dyn Seams>,
        data_dir: PathBuf,
        events: async_channel::Receiver<AppEvent>,
        cx: &mut Context<Self>,
    ) -> Self {
        let task = cx.spawn(async move |this, cx| {
            // Waits for an event, then takes every one queued behind it: one update and one redraw per batch.
            while let Ok(first) = events.recv().await {
                let mut batch = vec![first];
                while let Ok(e) = events.try_recv() {
                    batch.push(e);
                }
                // from here to `applied` the events hold the window's thread, what the views do about them included
                probe::mark_split("apply");
                let applied = this.update(cx, |grace, cx| {
                    for e in &batch {
                        grace.state_mut().reduce(e);
                        // the runner sends it once the watcher is on: `bench/gpui.mjs` waits for it under `--watch`
                        if matches!(e, AppEvent::Watch { on: true }) {
                            probe::mark("watch_on");
                        }
                    }
                    cx.notify();
                });
                probe::mark_split("applied");
                if applied.is_err() {
                    break; // the window is gone
                }
                // Rust-native (#320): the next batch waits for the next step of the marks' clock, so a run's results,
                // its turning marks and its bar share their frames, at most `spin::STEPS` a second however often Java
                // prints; an event after a quiet spell is applied at once. Nothing waits once no event comes (ADR 0030).
                cx.background_executor().timer(crate::spin::until_next_step_now()).await;
            }
        });
        // while a debug run waits, no mark turns (step debugger R7.2); this runs before any view draws the new state
        cx.observe_self(|grace, cx| crate::spin::hold(grace.state.paused.is_some(), cx))
            .detach();
        let (_, order) = async_channel::bounded(1);
        Self {
            state: Rc::new(AppState::new()),
            backend,
            seams,
            data_dir,
            order,
            _events: task,
        }
    }

    /// The state, to change it.
    pub fn state_mut(&mut self) -> &mut AppState {
        Rc::make_mut(&mut self.state)
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Runs a blocking call of the runner off the UI thread, in the order the calls were made, as Electron's main
    /// process took them one by one: a setting is in force before a run sent after it starts. An error becomes a
    /// notice, as `main.ts`'s `handle` made it.
    fn background(
        &mut self,
        cx: &mut Context<Self>,
        order: Order,
        call: impl FnOnce(&dyn Backend) -> std::io::Result<()> + Send + 'static,
    ) {
        let backend = Arc::clone(&self.backend);
        let (done, next) = async_channel::bounded::<()>(1);
        let before = std::mem::replace(&mut self.order, next);
        let task = cx.background_spawn(async move {
            let _ = before.recv().await; // fails once the call before has closed it
            if order == Order::Start {
                drop(done);
                call(backend.as_ref())
            } else {
                let result = call(backend.as_ref());
                drop(done);
                result
            }
        });
        Self::report(task, cx);
    }

    /// Runs a call at once, ahead of any waiting: Cancel must reach a run that holds the calls behind it.
    fn at_once(&self, cx: &mut Context<Self>, call: impl FnOnce(&dyn Backend) -> std::io::Result<()> + Send + 'static) {
        let backend = Arc::clone(&self.backend);
        let task = cx.background_spawn(async move { call(backend.as_ref()) });
        Self::report(task, cx);
    }

    fn report(task: Task<std::io::Result<()>>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            if let Err(e) = task.await {
                let _ = this.update(cx, |grace, cx| {
                    grace.state_mut().reduce(&AppEvent::notice(e.to_string()));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// At start (`main.ts`): reopens the last project, or says nothing is open, then sends the recent folders. The
    /// window shows the ground alone until one of them arrives, so the home screen never flashes before a project
    /// (HS-05).
    pub fn start(&mut self, cx: &mut Context<Self>) {
        let backend = Arc::clone(&self.backend);
        let dir = self.data_dir.clone();
        let task = cx.background_spawn(async move {
            let opened = match grace_core::settings::load_last_project(&dir) {
                Some(last) => backend.open(&last).map(|_| Vec::new()),
                None => Ok(backend.replay()),
            };
            backend.send_recent();
            // the status bar shows the version before any check ends, as `main.ts`'s `ready` sent it
            let updates = backend.updates().map(|view| AppEvent::Updates { view });
            let progress = backend
                .update_progress()
                .map(|p| AppEvent::UpdateProgress { progress: Some(p) });
            opened.map(|events| events.into_iter().chain(updates).chain(progress).collect::<Vec<_>>())
        });
        let backend = Arc::clone(&self.backend);
        cx.spawn(async move |this, cx| {
            let events = match task.await {
                Ok(events) => events,
                Err(e) => vec![AppEvent::notice(e.to_string())],
            };
            if !events.is_empty() {
                let _ = this.update(cx, |grace, cx| {
                    for e in &events {
                        grace.state_mut().reduce(e);
                    }
                    cx.notify();
                });
            }
            // after the reopen, whose project event would clear the result's notice (R10.7), and on a thread of its
            // own: the check delays neither the window nor the reopening (R2.2)
            cx.background_spawn(async move { backend.start_updates() }).detach();
        })
        .detach();
    }

    /// Open…: the folder dialog, starting next to the newest recent folder that still exists, then the folder.
    pub fn open_project(&mut self, cx: &mut Context<Self>) {
        let seams = Arc::clone(&self.seams);
        let data_dir = self.data_dir.clone();
        let backend = Arc::clone(&self.backend);
        let start = cx.background_spawn(async move { start_folder(&data_dir) });
        cx.spawn(async move |this, cx| {
            let start = start.await;
            let Some(folder) = seams.pick_folder(start, cx).await else {
                return;
            };
            let opened = cx
                .background_spawn(async move { backend.open(&folder.to_string_lossy()).map(|_| ()) })
                .await;
            if let Err(e) = opened {
                let _ = this.update(cx, |grace, cx| {
                    grace.state_mut().reduce(&AppEvent::notice(e.to_string()));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn open_recent(&mut self, root: String, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, move |b| b.open_recent(&root));
    }

    /// The empty tree's "Open <folder>/" (sub-folder offer R4).
    pub fn open_subfolder(&mut self, folder: String, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, move |b| b.open_subfolder(&folder));
    }

    pub fn remove_recent(&mut self, root: String, cx: &mut Context<Self>) {
        self.background(cx, Order::End, move |b| {
            b.remove_recent(&root);
            Ok(())
        });
    }

    pub fn send_recent(&mut self, cx: &mut Context<Self>) {
        self.background(cx, Order::End, |b| {
            b.send_recent();
            Ok(())
        });
    }

    /// Home: closes the project and goes back to the home screen.
    pub fn close_project(&mut self, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, |b| {
            b.close();
            Ok(())
        });
    }

    /// Refresh: lists the tests again.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, |b| b.refresh());
    }

    /// The toolbar's Watch toggle (watch mode R1). Allowed during a run.
    pub fn set_watch(&mut self, on: bool, cx: &mut Context<Self>) {
        self.background(cx, Order::End, move |b| {
            b.set_watch(on);
            Ok(())
        });
    }

    /// The notice's Build button: builds the project's Java code (build from the notice R1).
    pub fn build(&mut self, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, |b| b.build());
    }

    /// Run all: every test of the tree, whatever the filter hides (the runner applies the filter).
    pub fn run_all(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.state.tree.as_ref().map(|t| t.key.clone()) else {
            return;
        };
        self.background(cx, Order::Start, move |b| b.run(&key));
    }

    /// Re-run failed: the failed tests of the newest listed run.
    pub fn rerun_failed(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.state.history.first().map(|h| h.id.clone()) else {
            return;
        };
        self.rerun_failed_of(id, cx);
    }

    /// Re-run failed on a row of the History tab: that run's failed tests (RH-04).
    pub fn rerun_failed_of(&mut self, id: String, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, move |b| b.rerun_failed(&id));
    }

    /// Re-run on a row of the History tab: that run's node, or tests, on its environment and filter (RH-06).
    pub fn rerun(&mut self, id: String, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, move |b| b.rerun(&id));
    }

    /// Clear history, once the person confirmed it (RH-10). The runner refuses while it is busy.
    pub fn clear_history(&mut self, cx: &mut Context<Self>) {
        self.background(cx, Order::End, |b| {
            b.clear_history();
            Ok(())
        });
    }

    /// Runs the tests under a row of the tree.
    pub fn run(&mut self, key: String, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, move |b| b.run(&key));
    }

    /// A debug run of the tests under a row of the tree (the row's Debug button, Ctrl+Shift+Enter).
    pub fn debug(&mut self, key: String, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, move |b| b.debug(&key));
    }

    /// Pause, Continue, Step over or Step into. Sent in turn behind the calls made before it, which are all quick
    /// during a run, so a breakpoint toggled before Continue is in force, and two presses stay in order.
    pub fn debug_command(&mut self, command: DebugCommand, cx: &mut Context<Self>) {
        self.background(cx, Order::End, move |b| {
            b.debug_command(command);
            Ok(())
        });
    }

    /// The tree's selection, which the details pane shows.
    pub fn select(&mut self, key: &str, cx: &mut Context<Self>) {
        if probe::on() && self.state.selected.as_deref() != Some(key) {
            probe::mark("selected");
        }
        self.state_mut().select(key);
        cx.notify();
    }

    /// Selects a test the tree may not show: the tree opens the rows above it and scrolls to it (#229 R4.3).
    pub fn reveal(&mut self, key: &str, cx: &mut Context<Self>) {
        self.state_mut().reveal(key);
        cx.notify();
    }

    /// The bottom panel's tab.
    pub fn show_panel(&mut self, panel: grace_core::state::Panel, cx: &mut Context<Self>) {
        if self.state.panel != panel {
            self.state_mut().show_panel(panel);
            probe::mark("panel_shown");
            cx.notify();
        }
    }

    /// The call the details pane shows in place of the node.
    pub fn select_call(&mut self, at: grace_core::state::CallRef, cx: &mut Context<Self>) {
        self.state_mut().select_call(at);
        cx.notify();
    }

    /// A click on an HTTP status group's chip; `None` is All.
    pub fn toggle_group(&mut self, group: Option<grace_core::model::http::HttpGroup>, cx: &mut Context<Self>) {
        self.state_mut().toggle_group(group);
        cx.notify();
    }

    /// The tag filter. The window never edits the filter itself: the runner sends it back.
    pub fn set_filter(&mut self, filter: FilterState, cx: &mut Context<Self>) {
        self.background(cx, Order::End, move |b| {
            b.set_filter(filter);
            Ok(())
        });
    }

    /// The environment box's commit. The window never edits the environment itself: the runner sends it back.
    pub fn set_env(&mut self, name: Option<String>, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, move |b| b.set_env(name.as_deref()));
    }

    /// The threads box's commit, as the box holds it: the runner refuses anything but 1 to 32.
    pub fn set_threads(&mut self, n: serde_json::Value, cx: &mut Context<Self>) {
        self.background(cx, Order::End, move |b| {
            b.set_threads(&n);
            Ok(())
        });
    }

    /// The Properties dialog's Save: the answer comes once the runner has applied the edit, or refused it.
    pub fn save_properties(&mut self, edit: PropertiesEdit, cx: &mut Context<Self>) -> async_channel::Receiver<bool> {
        let (tx, rx) = async_channel::bounded(1);
        self.background(cx, Order::End, move |b| {
            let _ = tx.try_send(b.save_properties(&edit));
            Ok(())
        });
        rx
    }

    /// Import from file…: asks for a file, then reads its keys off the UI thread. `None` when no file was picked.
    pub fn import_properties(&mut self, cx: &mut Context<Self>) -> Task<Option<ImportResult>> {
        let seams = Arc::clone(&self.seams);
        cx.spawn(async move |_, cx| {
            let file = seams.pick_file(cx).await?;
            Some(
                cx.background_spawn(async move { grace_core::properties_file::read_properties_file(&file) })
                    .await,
            )
        })
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.at_once(cx, |b| {
            b.cancel();
            Ok(())
        });
    }

    /// Closes the startup modal without a choice (R4.5): nothing is saved, and the next start asks again.
    pub fn dismiss_prompt(&mut self, cx: &mut Context<Self>) {
        self.state_mut().dismiss_prompt();
        cx.notify();
    }

    /// Skip this version (R4.3): saved, so the modal does not come again for it; the marker stays.
    pub fn skip_update(&mut self, version: Version, cx: &mut Context<Self>) {
        self.background(cx, Order::End, move |b| {
            b.skip_update(version);
            Ok(())
        });
    }

    /// What's new: the version's release page, through the platform's link seam.
    pub fn whats_new(&mut self, version: Version, cx: &mut Context<Self>) {
        self.background(cx, Order::End, move |b| {
            b.whats_new(version);
            Ok(())
        });
    }

    /// Update (R4.4, R6.4): installs `version`, after saving auto-update first when the modal's box was ticked. The
    /// install lasts as long as the download, so the calls after it wait only for its start; Cancel, at once, still
    /// reaches it.
    pub fn install_update(&mut self, version: Version, auto_update: bool, cx: &mut Context<Self>) {
        if auto_update {
            self.background(cx, Order::End, |b| {
                b.set_update_settings(SettingsPatch {
                    auto_update: Some(true),
                    ..SettingsPatch::default()
                });
                Ok(())
            });
        }
        self.install_version(version, false, cx);
    }

    /// Install or Roll back from the version table (R6.4, R7): `use_saved_data` restores the data saved for `version`.
    pub fn install_version(&mut self, version: Version, use_saved_data: bool, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, move |b| {
            b.install_update(version, use_saved_data);
            Ok(())
        });
    }

    /// Cancel of the progress dialog (R8): stops the install under way, or closes a failure's message. At once, ahead of
    /// the install it stops, which holds the calls behind it.
    pub fn cancel_update(&mut self, cx: &mut Context<Self>) {
        self.at_once(cx, |b| {
            b.cancel_update();
            Ok(())
        });
    }

    /// Check for updates (R2.4): lasts up to the check's limit, so the calls after it wait only for its start; the
    /// updater sends `checking` and then what it found.
    pub fn check_updates(&mut self, cx: &mut Context<Self>) {
        self.background(cx, Order::Start, |b| {
            b.check_updates();
            Ok(())
        });
    }

    /// The channel and the two startup checkboxes (R5, R6.2), one key at a time.
    pub fn set_update_settings(&mut self, patch: SettingsPatch, cx: &mut Context<Self>) {
        self.background(cx, Order::End, move |b| {
            b.set_update_settings(patch);
            Ok(())
        });
    }

    /// Report: the last run's HTML report in the default browser, as `shell.openPath` opened it.
    pub fn open_report(&mut self, cx: &mut Context<Self>) {
        let backend = Arc::clone(&self.backend);
        let seams = Arc::clone(&self.seams);
        let path = cx.background_spawn(async move { backend.report_path() });
        cx.spawn(async move |_, cx| {
            if let Some(path) = path.await {
                cx.update(|cx| seams.open_path(&path, cx));
            }
        })
        .detach();
    }

    /// Report on a row of the History tab: that run's HTML report in the default browser (RH-02).
    pub fn open_run_report(&mut self, id: String, cx: &mut Context<Self>) {
        let backend = Arc::clone(&self.backend);
        let seams = Arc::clone(&self.seams);
        let path = cx.background_spawn(async move { backend.run_report_path(&id) });
        cx.spawn(async move |_, cx| {
            if let Some(path) = path.await {
                cx.update(|cx| seams.open_path(&path, cx));
            }
        })
        .detach();
    }

    /// A test's steps as its feature file has them, read off the UI thread (step debugger R4.1).
    pub fn steps(&self, key: String, cx: &mut Context<Self>) -> gpui::Task<Option<Vec<FileStep>>> {
        let backend = Arc::clone(&self.backend);
        cx.background_spawn(async move { backend.steps(&key) })
    }

    /// A step's breakpoint toggle. The window never edits the set itself: the runner sends it back.
    pub fn toggle_breakpoint(&mut self, file: String, line: u32, cx: &mut Context<Self>) {
        self.background(cx, Order::End, move |b| {
            b.toggle_breakpoint(&file, line);
            Ok(())
        });
    }

    /// The trend of the node `key` (the whole tree when None) over the stored runs, read from disk off the UI thread
    /// (trends R5.4): the strip of the History tab asks it.
    pub fn trend(
        &self,
        key: Option<String>,
        cx: &mut Context<Self>,
    ) -> gpui::Task<Vec<grace_core::model::trends::TrendPoint>> {
        let backend = Arc::clone(&self.backend);
        cx.background_spawn(async move { backend.trend(key.as_deref()) })
    }

    /// Export on a row of the History tab: asks where to save the run's report, writes it there as a zip off the UI
    /// thread and says where it went, or why it could not be written. Closing the dialog does nothing (ER-07).
    pub fn export_report(&mut self, id: String, cx: &mut Context<Self>) {
        let backend = Arc::clone(&self.backend);
        let seams = Arc::clone(&self.seams);
        let source = cx.background_spawn(async move { backend.export_source(&id) });
        cx.spawn(async move |this, cx| {
            let Some(source) = source.await else {
                return;
            };
            let Some(dest) = seams.pick_save(&source.name, cx).await else {
                return;
            };
            let to = dest.clone();
            let written = cx
                .background_spawn(async move { grace_core::report_zip::zip_report(&source.dir, &to) })
                .await;
            let text = match written {
                Ok(()) => format!("Report saved to {}", dest.display()),
                Err(e) => format!("The report could not be saved: {e}"),
            };
            let _ = this.update(cx, |grace, cx| {
                grace.state_mut().reduce(&AppEvent::notice(text));
                cx.notify();
            });
        })
        .detach();
    }

    /// Open in VS Code (OE-01 to OE-06): `file`, a tree path or the place Karate wrote, at `line`. The runner checks it is
    /// a file of the open project; a refusal and a machine without VS Code each say so in a notice.
    pub fn open_in_editor(&mut self, file: String, line: u32, cx: &mut Context<Self>) {
        let backend = Arc::clone(&self.backend);
        let seams = Arc::clone(&self.seams);
        let checked = cx.background_spawn(async move { backend.editor_file(&file) });
        cx.spawn(async move |this, cx| {
            let notice = match checked.await {
                None => Some("Grace opens only files of the open project"),
                Some(abs) => {
                    let url = grace_core::editor::vscode_url(&abs, line);
                    // Windows would otherwise offer to find an app for the link
                    let opened = cx.update(|cx| seams.open_url(&url, cx));
                    (!opened).then_some("Open in VS Code needs VS Code installed")
                }
            };
            if let Some(text) = notice {
                let _ = this.update(cx, |grace, cx| {
                    grace.state_mut().reduce(&AppEvent::notice(text));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Copy as cURL: puts `text` on the clipboard.
    pub fn copy(&self, text: &str, cx: &mut Context<Self>) {
        self.seams.copy(text, cx);
    }

    /// Cancels a run and waits for Java to end, off the UI thread.
    pub fn dispose(&self, cx: &App) -> Task<()> {
        let backend = Arc::clone(&self.backend);
        cx.background_spawn(async move { backend.dispose() })
    }
}

/// Where Open… starts: the parent of the newest recent folder that still exists (#82). `checkRecent` gives up on a
/// folder that does not answer within its time bound, so this never hangs on a dead share.
pub fn start_folder(data_dir: &Path) -> Option<PathBuf> {
    let recent = grace_core::settings::load_recent_projects(data_dir);
    let checked = grace_core::recent::RecentChecker::new().check(&recent);
    let newest = checked.into_iter().find(|r| r.exists)?;
    Path::new(&newest.path).parent().map(Path::to_path_buf)
}

/// The system's secret storage, or the e2e build's failing one when a test asks for it.
fn secret_box() -> Arc<dyn grace_core::secrets::SecretBox> {
    #[cfg(feature = "e2e")]
    if let Some(failing) = crate::e2e::failing_secrets() {
        return failing;
    }
    Arc::new(grace_core::secrets::os_secret_box())
}

/// A `Grace` with the app's runner, its events flowing into it.
pub fn new_app(
    data_dir: PathBuf,
    vendor: grace_core::vendor::VendorPaths,
    seams: Arc<dyn Seams>,
    leftovers: Arc<crate::updates::Leftovers>,
    cx: &mut App,
) -> Entity<Grace> {
    let (tx, rx) = events();
    let updates_tx = tx.clone();
    let mut options = RunnerOptions::new(
        data_dir.clone(),
        vendor,
        secret_box(),
        Arc::new(move |e| {
            let _ = tx.try_send(e); // unbounded: fails only once the window is gone
        }),
    );
    // an end-to-end test runs only the wrapper it wrote, never the machine's Maven or Gradle (find-build-tools, Tests)
    options.lookup_env = cfg!(feature = "e2e").then(Vec::new);
    let runner = Runner::with_options(options);
    // What's new, the release page: the updater asks from its thread, the UI thread opens it through the seam
    if let Some((links, quits)) = crate::updates::attach(&runner, &data_dir, updates_tx, leftovers) {
        cx.set_global(quits);
        let seams = Arc::clone(&seams);
        cx.spawn(async move |cx| {
            while let Ok(url) = links.recv().await {
                cx.update(|cx| seams.open_url(&url, cx));
            }
        })
        .detach();
    }
    cx.new(|cx| Grace::new(Arc::new(runner), seams, data_dir, rx, cx))
}

#[cfg(test)]
pub mod fake {
    //! A runner for view tests: records each call and sends the events a test gives it.
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    pub struct FakeBackend {
        pub calls: Mutex<Vec<String>>,
        /// The trends asked for, apart from `calls`: the History tab asks one whenever it shows.
        pub asked: Mutex<Vec<String>>,
        /// Each edit Save sent.
        pub edits: Mutex<Vec<PropertiesEdit>>,
        /// Answers Save with false, as the runner does after a notice.
        pub refuse_save: std::sync::atomic::AtomicBool,
        /// Answers every file with "not a file of the open project".
        pub refuse_editor: std::sync::atomic::AtomicBool,
        /// The run folder Export zips, for a test that writes a real zip; none is a folder that is not there.
        pub export_dir: Mutex<Option<PathBuf>>,
        /// What `trend` answers for a key, the whole tree being `None`; an empty trend for a key not set.
        pub trends: Mutex<std::collections::HashMap<Option<String>, Vec<grace_core::model::trends::TrendPoint>>>,
        /// What `steps` answers for a test; none for a key not set, as for a file that cannot be read.
        pub steps: Mutex<std::collections::HashMap<String, Vec<FileStep>>>,
        /// The tests `steps` was asked for, apart from `calls`: Details asks as it shows a test.
        pub steps_asked: Mutex<Vec<String>>,
        /// What `updates` answers: none is a backend with no updater.
        pub updates: Mutex<Option<UpdateView>>,
    }

    impl FakeBackend {
        pub fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
        pub fn trends_asked(&self) -> Vec<String> {
            self.asked.lock().unwrap().clone()
        }
        fn record(&self, call: String) {
            self.calls.lock().unwrap().push(call);
        }
    }

    impl Backend for FakeBackend {
        fn open(&self, root: &str) -> std::io::Result<bool> {
            self.record(format!("open {root}"));
            Ok(true)
        }
        fn open_recent(&self, root: &str) -> std::io::Result<()> {
            self.record(format!("open_recent {root}"));
            Ok(())
        }
        fn open_subfolder(&self, folder: &str) -> std::io::Result<()> {
            self.record(format!("open_subfolder {folder}"));
            Ok(())
        }
        fn remove_recent(&self, root: &str) {
            self.record(format!("remove_recent {root}"));
        }
        fn send_recent(&self) {
            self.record("send_recent".into());
        }
        fn close(&self) {
            self.record("close".into());
        }
        fn dispose(&self) {
            self.record("dispose".into());
        }
        fn replay(&self) -> Vec<AppEvent> {
            self.record("replay".into());
            vec![AppEvent::Opening { root: None }, AppEvent::Busy { busy: false }]
        }
        fn set_watch(&self, on: bool) {
            self.record(format!("set_watch {on}"));
        }
        fn refresh(&self) -> std::io::Result<()> {
            self.record("refresh".into());
            Ok(())
        }
        fn build(&self) -> std::io::Result<()> {
            self.record("build".into());
            Ok(())
        }
        fn run(&self, key: &str) -> std::io::Result<()> {
            self.record(format!("run {key}"));
            Ok(())
        }
        fn debug(&self, key: &str) -> std::io::Result<()> {
            self.record(format!("debug {key}"));
            Ok(())
        }
        fn debug_command(&self, command: DebugCommand) {
            self.record(format!("debug_command {command:?}"));
        }
        fn rerun(&self, id: &str) -> std::io::Result<()> {
            self.record(format!("rerun {id}"));
            Ok(())
        }
        fn rerun_failed(&self, id: &str) -> std::io::Result<()> {
            self.record(format!("rerun_failed {id}"));
            Ok(())
        }
        fn clear_history(&self) {
            self.record("clear_history".into());
        }
        fn cancel(&self) {
            self.record("cancel".into());
        }
        fn set_filter(&self, filter: FilterState) {
            self.record(format!("set_filter {}", serde_json::to_string(&filter).unwrap()));
        }
        fn set_env(&self, name: Option<&str>) -> std::io::Result<()> {
            self.record(format!("set_env {}", name.unwrap_or("null")));
            Ok(())
        }
        fn set_threads(&self, n: &serde_json::Value) {
            self.record(format!("set_threads {n}"));
        }
        fn save_properties(&self, edit: &PropertiesEdit) -> bool {
            self.record("save_properties".into());
            self.edits.lock().unwrap().push(edit.clone());
            !self.refuse_save.load(std::sync::atomic::Ordering::SeqCst)
        }
        fn report_path(&self) -> Option<PathBuf> {
            self.record("report_path".into());
            Some(PathBuf::from("/out/karate-summary.html"))
        }
        fn run_report_path(&self, id: &str) -> Option<PathBuf> {
            self.record(format!("run_report_path {id}"));
            Some(PathBuf::from(format!("/runs/{id}/karate-summary.html")))
        }
        fn export_source(&self, id: &str) -> Option<grace_core::runner::ExportSource> {
            self.record(format!("export_source {id}"));
            Some(grace_core::runner::ExportSource {
                dir: self
                    .export_dir
                    .lock()
                    .unwrap()
                    .clone()
                    .unwrap_or_else(|| PathBuf::from(format!("/runs/{id}"))),
                name: format!("p-report-{id}.zip"),
            })
        }
        fn editor_file(&self, file: &str) -> Option<PathBuf> {
            self.record(format!("editor_file {file}"));
            (!self.refuse_editor.load(std::sync::atomic::Ordering::SeqCst)).then(|| PathBuf::from(file))
        }
        fn steps(&self, key: &str) -> Option<Vec<FileStep>> {
            self.steps_asked.lock().unwrap().push(key.into());
            self.steps.lock().unwrap().get(key).cloned()
        }
        fn toggle_breakpoint(&self, file: &str, line: u32) {
            self.record(format!("toggle_breakpoint {file} {line}"));
        }
        fn start_updates(&self) {
            self.record("start_updates".into());
        }
        fn updates(&self) -> Option<UpdateView> {
            self.updates.lock().unwrap().clone()
        }
        fn check_updates(&self) {
            self.record("check_updates".into());
        }
        fn set_update_settings(&self, patch: SettingsPatch) {
            self.record(format!("set_update_settings {patch:?}"));
        }
        fn skip_update(&self, version: Version) {
            self.record(format!("skip_update {version}"));
        }
        fn whats_new(&self, version: Version) {
            self.record(format!("whats_new {version}"));
        }
        fn install_update(&self, version: Version, use_saved_data: bool) {
            self.record(format!("install_update {version} {use_saved_data}"));
        }
        fn cancel_update(&self) {
            self.record("cancel_update".into());
        }
        fn trend(&self, key: Option<&str>) -> Vec<grace_core::model::trends::TrendPoint> {
            self.asked
                .lock()
                .unwrap()
                .push(format!("trend {}", key.unwrap_or("null")));
            let answers = self.trends.lock().unwrap();
            answers.get(&key.map(str::to_owned)).cloned().unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::FakeBackend;
    use super::*;
    use crate::seams::fake::FakeSeams;
    use gpui::TestAppContext;
    use grace_core::model::events::RecentEntry;

    fn grace(cx: &mut TestAppContext) -> (Entity<Grace>, Arc<FakeBackend>, Events) {
        let backend = Arc::new(FakeBackend::default());
        let (tx, rx) = events();
        let b: Arc<dyn Backend> = backend.clone();
        let g = cx.update(|cx| cx.new(|cx| Grace::new(b, Arc::new(FakeSeams::default()), PathBuf::new(), rx, cx)));
        (g, backend, tx)
    }

    #[gpui::test]
    fn applies_the_runners_events_as_they_come(cx: &mut TestAppContext) {
        let (g, _, tx) = grace(cx);
        tx.try_send(AppEvent::notice("hi")).unwrap();
        tx.try_send(AppEvent::Recent {
            entries: vec![RecentEntry {
                path: "D:/p".into(),
                exists: true,
            }],
        })
        .unwrap();
        cx.run_until_parked();
        g.read_with(cx, |g, _| {
            assert_eq!(g.state.notice.as_ref().unwrap().text, "hi");
            assert_eq!(g.state.recent.as_ref().unwrap().len(), 1);
        });
    }

    /// `bench.mjs --split`: what a batch of events holds the window's thread for, the views' answer to it included.
    #[gpui::test]
    fn a_splits_probe_marks_each_batch_of_events(cx: &mut TestAppContext) {
        use crate::probe::testing::{marks, set_on, set_split};
        let (g, _, tx) = grace(cx);
        let _seen = cx.update(|cx| cx.observe(&g, |_, _| crate::probe::mark("seen")));
        set_on(true);
        tx.try_send(AppEvent::notice("one")).unwrap();
        cx.run_until_parked();
        assert_eq!(
            marks(),
            ["seen"],
            "only for a split: the bench's rounds do not pay for it"
        );
        set_split();
        cx.executor().advance_clock(crate::spin::TURN / crate::spin::STEPS);
        tx.try_send(AppEvent::notice("two")).unwrap();
        cx.run_until_parked();
        assert_eq!(marks(), ["apply", "seen", "applied"]);
        set_on(false);
    }

    /// #320: a batch that comes right after another waits for the next step of the marks' clock, so a run draws at
    /// most `spin::STEPS` frames a second.
    #[gpui::test]
    fn holds_the_next_batch_until_the_next_step(cx: &mut TestAppContext) {
        let (g, _, tx) = grace(cx);
        let notice = |g: &Entity<Grace>, cx: &mut TestAppContext| {
            g.read_with(cx, |g, _| g.state.notice.as_ref().map(|n| n.text.clone()))
        };
        tx.try_send(AppEvent::notice("one")).unwrap();
        cx.run_until_parked();
        assert_eq!(
            notice(&g, cx).as_deref(),
            Some("one"),
            "an event after a quiet spell, at once"
        );
        tx.try_send(AppEvent::notice("two")).unwrap();
        cx.run_until_parked();
        assert_eq!(notice(&g, cx).as_deref(), Some("one"), "held");
        cx.executor().advance_clock(crate::spin::TURN / crate::spin::STEPS);
        cx.run_until_parked();
        assert_eq!(notice(&g, cx).as_deref(), Some("two"), "at the next step");
    }

    #[gpui::test]
    fn calls_the_runner_off_the_ui_thread(cx: &mut TestAppContext) {
        let (g, backend, _tx) = grace(cx);
        g.update(cx, |g, cx| {
            g.open_recent("D:/p".into(), cx);
            g.remove_recent("D:/q".into(), cx);
        });
        cx.run_until_parked();
        let mut calls = backend.calls();
        calls.sort();
        assert_eq!(calls, ["open_recent D:/p", "remove_recent D:/q"]);
    }

    #[gpui::test(iterations = 20)]
    fn a_setting_is_in_force_before_a_run_sent_after_it(cx: &mut TestAppContext) {
        let (g, backend, _tx) = grace(cx);
        g.update(cx, |g, cx| {
            g.state_mut().tree = Some(crate::testing::tree(1));
            g.set_threads(serde_json::json!(2), cx);
            g.run_all(cx);
            g.set_filter(grace_core::model::tags::no_filter(), cx);
            g.refresh(cx);
        });
        cx.run_until_parked();
        let calls: Vec<String> = backend
            .calls()
            .into_iter()
            .map(|c| c[..c.find(' ').unwrap_or(c.len())].to_string())
            .collect();
        assert_eq!(calls, ["set_threads", "run", "set_filter", "refresh"]);
    }

    #[gpui::test]
    fn a_first_start_says_nothing_is_open_and_sends_the_recent_folders(cx: &mut TestAppContext) {
        let (g, backend, _tx) = grace(cx);
        g.update(cx, |g, cx| g.start(cx));
        cx.run_until_parked();
        assert_eq!(backend.calls(), ["replay", "send_recent", "start_updates"]);
        g.read_with(cx, |g, _| assert!(g.state.loaded && g.state.home()));
    }

    /// R2.2: the updater starts after the reopen and on a thread of its own, and the status bar has the version at
    /// once, before any check ends (`main.ts`'s `ready`).
    #[gpui::test]
    fn the_updater_starts_after_the_reopen_and_the_version_shows_before_any_check(cx: &mut TestAppContext) {
        let (g, backend, _tx) = grace(cx);
        let view = crate::testing::update_view("1.0.0-rc.5", &["1.0.0-rc.6"]);
        *backend.updates.lock().unwrap() = Some(view.clone());
        g.update(cx, |g, cx| g.start(cx));
        cx.run_until_parked();
        assert_eq!(backend.calls().last().map(String::as_str), Some("start_updates"));
        g.read_with(cx, |g, _| assert_eq!(g.state.updates, Some(view)));
    }

    /// R4.4: a ticked box saves auto-update before the install is asked; Skip and a plain Update save nothing more.
    #[gpui::test(iterations = 20)]
    fn the_update_buttons_call_the_updater_in_order(cx: &mut TestAppContext) {
        let (g, backend, _tx) = grace(cx);
        let v: Version = "1.0.0-rc.6".parse().unwrap();
        g.update(cx, |g, cx| {
            g.install_update(v, true, cx);
            g.skip_update(v, cx);
            g.whats_new(v, cx);
        });
        cx.run_until_parked();
        assert_eq!(
            backend.calls(),
            [
                "set_update_settings SettingsPatch { channel: None, check_at_startup: None, auto_update: Some(true) }",
                "install_update 1.0.0-rc.6 false",
                "skip_update 1.0.0-rc.6",
                "whats_new 1.0.0-rc.6"
            ]
        );
    }

    #[gpui::test]
    fn open_asks_for_a_folder_and_opens_it(cx: &mut TestAppContext) {
        let backend = Arc::new(FakeBackend::default());
        let seams = Arc::new(FakeSeams::answering(Some("/work/api")));
        let (_tx, rx) = events();
        let b: Arc<dyn Backend> = backend.clone();
        let s: Arc<dyn Seams> = seams.clone();
        let dir = std::env::temp_dir().join("grace-open-test-none");
        let g = cx.update(|cx| cx.new(|cx| Grace::new(b, s, dir, rx, cx)));
        g.update(cx, |g, cx| g.open_project(cx));
        cx.run_until_parked();
        assert_eq!(backend.calls(), ["open /work/api"]);
        assert_eq!(seams.asked(), vec![None]); // no recent folder: the dialog's own start
    }

    mod open_in_editor {
        use super::*;

        fn editor(cx: &mut TestAppContext) -> (Entity<Grace>, Arc<FakeBackend>, Arc<FakeSeams>) {
            let backend = Arc::new(FakeBackend::default());
            let seams = Arc::new(FakeSeams::default());
            let (_tx, rx) = events();
            std::mem::forget(_tx);
            let (b, s): (Arc<dyn Backend>, Arc<dyn Seams>) = (backend.clone(), seams.clone());
            let g = cx.update(|cx| cx.new(|cx| Grace::new(b, s, PathBuf::new(), rx, cx)));
            (g, backend, seams)
        }

        fn notice(g: &Entity<Grace>, cx: &mut TestAppContext) -> Option<String> {
            g.read_with(cx, |g, _| g.state.notice.as_ref().map(|n| n.text.clone()))
        }

        #[gpui::test]
        fn hands_the_checked_file_to_the_system_as_a_vs_code_link(cx: &mut TestAppContext) {
            let (g, backend, seams) = editor(cx);
            g.update(cx, |g, cx| g.open_in_editor("C:/p/tests/a#b.feature".into(), 12, cx));
            cx.run_until_parked();
            assert_eq!(backend.calls(), ["editor_file C:/p/tests/a#b.feature"]);
            assert_eq!(seams.urls(), ["vscode://file/C:/p/tests/a%23b.feature:12"]);
            assert_eq!(notice(&g, cx), None);
        }

        #[gpui::test]
        fn says_so_and_opens_nothing_for_a_file_outside_the_open_project(cx: &mut TestAppContext) {
            let (g, backend, seams) = editor(cx);
            backend.refuse_editor.store(true, std::sync::atomic::Ordering::SeqCst);
            g.update(cx, |g, cx| g.open_in_editor("C:/Windows/win.ini".into(), 1, cx));
            cx.run_until_parked();
            assert_eq!(
                notice(&g, cx).as_deref(),
                Some("Grace opens only files of the open project")
            );
            assert!(seams.urls().is_empty());
        }

        #[gpui::test]
        fn says_so_and_opens_nothing_when_no_program_takes_the_link(cx: &mut TestAppContext) {
            let (g, _, seams) = editor(cx);
            seams.no_program.store(true, std::sync::atomic::Ordering::SeqCst);
            g.update(cx, |g, cx| g.open_in_editor("C:/p/tests/a.feature".into(), 3, cx));
            cx.run_until_parked();
            assert_eq!(
                notice(&g, cx).as_deref(),
                Some("Open in VS Code needs VS Code installed")
            );
            assert!(seams.urls().is_empty());
        }
    }
}
