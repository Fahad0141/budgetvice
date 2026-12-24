//! The window: the questions, a line that explains them, and Play.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    COLORREF, ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, COLOR_GRAYTEXT, COLOR_WINDOW,
    COLOR_WINDOWTEXT, CreateFontIndirectW, DIB_RGB_COLORS, DT_CENTER, DT_LEFT, DT_NOPREFIX,
    DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawFocusRect, DrawTextW, EndPaint, GetMonitorInfoW,
    GetSysColor, GetSysColorBrush, HDC, HFONT, InvalidateRect, LOGFONTW, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow, PAINTSTRUCT, SelectObject,
    SetBkColor, SetBkMode, SetDIBitsToDevice, SetTextColor, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::{
    DRAWITEMSTRUCT, ICC_PROGRESS_CLASS, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX,
    InitCommonControlsEx, ODS_DISABLED, ODS_FOCUS, ODS_NOFOCUSRECT, ODS_SELECTED, PBM_SETMARQUEE,
    PBM_SETPOS, PBM_SETRANGE32, PBS_MARQUEE,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, SetFocus, VK_RETURN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::{PCWSTR, w};

use crate::art;
use crate::choices::{Choices, QUESTIONS, Size, extras, sizes};
use crate::engine::{self, Folders};
use crate::start::{End, News, Start, obstacle};
use crate::system::{self, Together, say, wide};

const CLASS: PCWSTR = w!("BudgetVice");
const NEWS: u32 = WM_APP + 1;
const END: u32 = WM_APP + 2;
const SS_NOPREFIX: u32 = 0x80;
const SS_CENTERIMAGE: u32 = 0x200;
const DM_GETDEFID: u32 = WM_USER;
const DC_HASDEFID: isize = 0x534B;

// Places and sizes for a screen at 100 %.
const WIDTH: i32 = 468;
const HEIGHT: i32 = 526;
const HEAD: i32 = 96;
const EDGE: i32 = 24;
const ANSWER: i32 = 158;
const ROW: i32 = 36;
const LINE: i32 = 26;

/// What Enter and Esc stand for.
const PLAY: usize = IDOK as usize;
const LEAVE: usize = IDCANCEL as usize;
const BROWSE: usize = 100;
const FOLDER: usize = 101;
/// The resolutions; the lists of [`QUESTIONS`] follow.
const LISTS: usize = 200;

const FOLDER_HINT: &str =
    "The folder of your own copy of the game, the one with game_scarlett_master.exe in it.";
const SIZE_HINT: &str =
    "It may be larger than your screen: scaled down, the picture looks calmer. Larger is slower.";

#[derive(Clone, Copy, PartialEq)]
enum State {
    Ready,
    /// Between Play and the title's window.
    Busy,
    /// The title runs, and this window is hidden.
    Playing,
}

struct Window {
    handle: HWND,
    labels: [HWND; 2 + QUESTIONS.len()],
    folder: HWND,
    browse: HWND,
    lists: [HWND; 1 + QUESTIONS.len()],
    hint: HWND,
    bar: HWND,
    play: HWND,
    at: Arc<Folders>,
    card: String,
    sizes: Vec<Size>,
    choices: RefCell<Choices>,
    state: Cell<State>,
    /// When Play turned into Stop or back.
    turned: Cell<Option<Instant>>,
    /// Close as soon as the thread behind Play has ended.
    leave: Cell<bool>,
    stop: Arc<AtomicBool>,
    preparing: RefCell<Arc<Together>>,
    dpi: Cell<i32>,
    /// For text, for the window's name, for the line below it and for Play.
    fonts: Cell<[HFONT; 4]>,
    focus: Cell<HWND>,
}

/// Opens the window and stays until it is closed.
pub fn open() {
    // SAFETY: the mutex is never let go of on purpose: it ends with the process.
    let second = unsafe {
        CreateMutexW(null(), 0, w!(r"Local\BudgetVice"));
        GetLastError() == ERROR_ALREADY_EXISTS
    };
    if second {
        return show_the_first();
    }
    let root = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_owned))
        .unwrap_or_default();
    let window = Window::new(Folders { root });
    window.show();
    let mut message = MSG::default();
    // SAFETY: the usual loop; `window` lives until it has ended.
    unsafe {
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            // Enter held down is one Enter, not Play and Stop by turns.
            let held = message.lParam & (1 << 30) != 0;
            if message.message == WM_KEYDOWN && message.wParam == VK_RETURN as usize && held {
                continue;
            }
            if IsDialogMessageW(window.handle, &message) == 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

fn show_the_first() {
    // SAFETY: plain calls on a window that may be gone by then.
    unsafe {
        let first = FindWindowW(CLASS, null());
        if !first.is_null() && IsWindowVisible(first) != 0 {
            ShowWindow(first, SW_RESTORE);
            SetForegroundWindow(first);
        } else {
            say(null_mut(), "The game is still running.", MB_ICONINFORMATION);
        }
    }
}

impl Window {
    fn new(at: Folders) -> Box<Self> {
        // SAFETY: the class and the controls are made with texts that end
        // with a zero, and every handle is used by this thread alone.
        unsafe {
            let all = INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_STANDARD_CLASSES | ICC_PROGRESS_CLASS,
            };
            InitCommonControlsEx(&all);
            let module = GetModuleHandleW(null());
            let icon = |size| LoadImageW(module, 1 as PCWSTR, IMAGE_ICON, size, size, LR_SHARED);
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(procedure),
                hInstance: module,
                hIcon: icon(GetSystemMetrics(SM_CXICON)),
                hIconSm: icon(GetSystemMetrics(SM_CXSMICON)),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: GetSysColorBrush(COLOR_WINDOW),
                lpszClassName: CLASS,
                ..Default::default()
            };
            RegisterClassExW(&class);
            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
            let handle = CreateWindowExW(
                0,
                CLASS,
                CLASS,
                style,
                CW_USEDEFAULT,
                0,
                100,
                100,
                null_mut(),
                null_mut(),
                module,
                null(),
            );
            let control = |class: PCWSTR, text: &str, style: u32, extra: u32, id: usize| {
                let style = WS_CHILD | WS_VISIBLE | style;
                CreateWindowExW(
                    extra,
                    class,
                    wide(text).as_ptr(),
                    style,
                    0,
                    0,
                    10,
                    10,
                    handle,
                    id as HMENU,
                    module,
                    null(),
                )
            };
            let label = |text: &str| control(w!("STATIC"), text, SS_CENTERIMAGE, 0, 0);
            let list = |id| {
                let style = CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP;
                control(w!("COMBOBOX"), "", style, 0, LISTS + id)
            };

            let mut monitor = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            GetMonitorInfoW(
                MonitorFromWindow(handle, MONITOR_DEFAULTTOPRIMARY),
                &mut monitor,
            );
            let place = monitor.rcMonitor;
            let screen = (
                (place.right - place.left).max(0) as u32,
                (place.bottom - place.top).max(0) as u32,
            );
            let (card, memory) =
                system::card().map_or((String::new(), None), |(name, gib)| (name, Some(gib)));
            let suggested = Choices::suggested(memory, screen);
            let best = suggested.size;
            let choices = suggested.with(&at.answered());
            let mut offered = sizes(screen);
            if !offered.contains(&choices.size) {
                offered.push(choices.size);
            }

            // Made in the order Tab goes through them, each after its label.
            let mut labels = [null_mut(); 2 + QUESTIONS.len()];
            let mut lists = [null_mut(); 1 + QUESTIONS.len()];
            labels[0] = label("Game folder");
            let folder = control(
                w!("EDIT"),
                &choices.game.to_string_lossy(),
                WS_TABSTOP | ES_AUTOHSCROLL as u32,
                WS_EX_CLIENTEDGE,
                FOLDER,
            );
            let browse = control(w!("BUTTON"), "Browse…", WS_TABSTOP, 0, BROWSE);
            labels[1] = label("Resolution");
            lists[0] = list(0);
            for &(w, h) in &offered {
                let note = if (w, h) == best { " (recommended)" } else { "" };
                add(lists[0], &format!("{w} x {h}{note}"));
            }
            choose(
                lists[0],
                offered.iter().position(|&s| s == choices.size).unwrap_or(0),
            );
            for (i, question) in QUESTIONS.iter().enumerate() {
                labels[2 + i] = label(question.label);
                lists[1 + i] = list(1 + i);
                for answer in question.answers {
                    add(lists[1 + i], answer.text);
                }
                choose(lists[1 + i], choices.answers[i]);
            }
            let play = control(
                w!("BUTTON"),
                "Play",
                BS_OWNERDRAW as u32 | WS_TABSTOP,
                0,
                PLAY,
            );
            let hint = control(w!("STATIC"), "", SS_NOPREFIX, 0, 0);
            let bar = control(w!("msctls_progress32"), "", 0, 0, 0);
            ShowWindow(bar, SW_HIDE);

            let window = Box::new(Self {
                handle,
                labels,
                folder,
                browse,
                lists,
                hint,
                bar,
                play,
                at: Arc::new(at),
                card,
                sizes: offered,
                choices: RefCell::new(choices),
                state: Cell::new(State::Ready),
                turned: Cell::new(None),
                leave: Cell::new(false),
                stop: Arc::default(),
                preparing: RefCell::new(Arc::new(Together::new())),
                dpi: Cell::new(96),
                fonts: Cell::new([null_mut(); 4]),
                focus: Cell::new(null_mut()),
            });
            SetWindowLongPtrW(handle, GWLP_USERDATA, &raw const *window as isize);
            window
        }
    }

    /// Shows the window in the middle of the screen.
    fn show(&self) {
        // SAFETY: calls on our own windows from their thread.
        unsafe {
            self.fit(GetDpiForWindow(self.handle), None);
            ShowWindow(self.handle, SW_SHOWNORMAL);
            let known = !self.choices.borrow().game.as_os_str().is_empty();
            SetFocus(if known { self.play } else { self.browse });
            self.explain(if known { "" } else { FOLDER_HINT });
        }
    }

    /// Takes the size that belongs to the screen's scale, or the largest one
    /// its height has room for, with this corner or in the middle.
    fn fit(&self, dpi: u32, corner: Option<(i32, i32)>) {
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: calls on our own windows from their thread; the results
        // outlive the calls.
        unsafe {
            let near = if corner.is_some() {
                MONITOR_DEFAULTTONEAREST
            } else {
                MONITOR_DEFAULTTOPRIMARY
            };
            GetMonitorInfoW(MonitorFromWindow(self.handle, near), &mut monitor);
            let room = monitor.rcWork;
            let largest = (room.bottom - room.top) * 96 / (HEIGHT + 48);
            self.dpi.set((dpi as i32).min(largest).max(72));
            let mut frame = RECT {
                left: 0,
                top: 0,
                right: self.px(WIDTH),
                bottom: self.px(HEIGHT),
            };
            let style = GetWindowLongPtrW(self.handle, GWL_STYLE) as u32;
            AdjustWindowRectExForDpi(&mut frame, style, 0, 0, dpi);
            let (w, h) = (frame.right - frame.left, frame.bottom - frame.top);
            let middle = (
                (room.left + room.right - w) / 2,
                (room.top + room.bottom - h) / 2,
            );
            let (x, y) = corner.unwrap_or(middle);
            SetWindowPos(
                self.handle,
                null_mut(),
                x,
                y.max(room.top),
                w,
                h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        self.arrange();
    }

    /// A length at 100 % in the pixels of this screen.
    fn px(&self, length: i32) -> i32 {
        (length * self.dpi.get() + 48) / 96
    }

    /// Puts everything in its place, for the scale the screen has now.
    fn arrange(&self) {
        let font = |size: i32, weight: u32, face: &str| {
            let mut font = LOGFONTW {
                lfHeight: -self.px(size),
                lfWeight: weight as i32,
                ..Default::default()
            };
            for (to, from) in font.lfFaceName.iter_mut().zip(face.encode_utf16()) {
                *to = from;
            }
            // SAFETY: `font` is filled in and outlives the call.
            unsafe { CreateFontIndirectW(&font) }
        };
        let text = font(14, 400, "Segoe UI");
        let new = [
            text,
            font(28, 600, "Segoe UI Semibold"),
            text,
            font(18, 600, "Segoe UI Semibold"),
        ];
        let old = self.fonts.replace(new);
        let row = |i: usize| HEAD + 18 + ROW * i as i32;
        // SAFETY: calls on our own windows from their thread; the old fonts
        // are let go of when no control has them any more.
        unsafe {
            let put = |control: HWND, x: i32, y: i32, w: i32, h: i32| {
                SendMessageW(control, WM_SETFONT, text as WPARAM, 0);
                let (x, y, w, h) = (self.px(x), self.px(y), self.px(w), self.px(h));
                SetWindowPos(
                    control,
                    null_mut(),
                    x,
                    y,
                    w,
                    h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            };
            let answer = WIDTH - EDGE - ANSWER;
            for (i, &label) in self.labels.iter().enumerate() {
                put(label, EDGE, row(i), ANSWER - EDGE - 8, LINE);
            }
            put(self.folder, ANSWER, row(0), answer - 88, LINE);
            put(self.browse, WIDTH - EDGE - 80, row(0) - 1, 80, LINE + 2);
            for (i, &list) in self.lists.iter().enumerate() {
                // The height is that of the opened list.
                put(list, ANSWER, row(1 + i), answer, 300);
                SendMessageW(
                    list,
                    CB_SETITEMHEIGHT,
                    usize::MAX,
                    self.px(LINE - 6) as isize,
                );
            }
            let below = row(self.labels.len());
            put(self.hint, EDGE, below + 2, WIDTH - 2 * EDGE, 38);
            put(self.bar, EDGE, below + 42, WIDTH - 2 * EDGE, 6);
            put(self.play, EDGE, HEIGHT - 20 - 44, WIDTH - 2 * EDGE, 44);
            for (i, font) in old.into_iter().enumerate() {
                if !font.is_null() && old[..i].iter().all(|&f| f != font) {
                    DeleteObject(font);
                }
            }
            InvalidateRect(self.handle, null(), 1);
        }
    }

    fn explain(&self, text: &str) {
        // SAFETY: the text ends with a zero and outlives the call.
        unsafe { SetWindowTextW(self.hint, wide(text).as_ptr()) };
    }

    /// What the window shows now, as choices, with the switches that
    /// `vice.ini` has now: it may have been edited in the meantime.
    fn read(&self) -> Choices {
        let mut text = [0u16; 2048];
        // SAFETY: the buffer is as large as said.
        let length = unsafe { GetWindowTextW(self.folder, text.as_mut_ptr(), text.len() as i32) };
        // SAFETY: a list answers with the number of the line chosen.
        let chosen = |list| unsafe { SendMessageW(list, CB_GETCURSEL, 0, 0) }.max(0) as usize;
        let mut choices = self.choices.borrow().clone();
        choices.extras = extras(&self.at.answered());
        choices.game =
            engine::game_folder(&String::from_utf16_lossy(&text[..length.max(0) as usize]));
        choices.size = self.sizes[chosen(self.lists[0]).min(self.sizes.len() - 1)];
        for (i, question) in QUESTIONS.iter().enumerate() {
            choices.answers[i] = chosen(self.lists[1 + i]).min(question.answers.len() - 1);
        }
        choices
    }

    /// Remembers what the window shows.
    fn save(&self) -> std::io::Result<()> {
        let choices = self.read();
        *self.choices.borrow_mut() = choices.clone();
        std::fs::write(self.at.answers(), choices.text())
    }

    fn command(&self, id: usize, what: u32) {
        match (id, what) {
            (BROWSE, BN_CLICKED) => {
                self.browse();
            }
            (FOLDER, EN_SETFOCUS) => self.explain(FOLDER_HINT),
            (LISTS, CBN_SETFOCUS | CBN_DROPDOWN) => self.explain(SIZE_HINT),
            (id, CBN_SETFOCUS | CBN_DROPDOWN) if id > LISTS && id <= LISTS + QUESTIONS.len() => {
                self.explain(QUESTIONS[id - LISTS - 1].hint);
            }
            (PLAY, BN_CLICKED) => {
                // The second half of a hasty double-click means nothing.
                let hasty = |turned: Instant| turned.elapsed() < Duration::from_secs(1);
                match self.state.get() {
                    _ if self.turned.get().is_some_and(hasty) => {}
                    State::Ready => self.start(),
                    _ => self.stop(),
                }
            }
            (LEAVE, BN_CLICKED) => match self.state.get() {
                State::Ready => self.close(),
                _ => self.stop(),
            },
            _ => {}
        }
    }

    /// Lets the player pick the title's program; whether they did.
    fn browse(&self) -> bool {
        let picked = system::pick(
            self.handle,
            "Where is your copy of the game?",
            engine::GAME,
            &self.read().game,
        );
        let Some(folder) = picked
            .as_deref()
            .map(|p| engine::game_folder(&p.to_string_lossy()))
        else {
            return false;
        };
        // SAFETY: the text ends with a zero and outlives the call.
        unsafe {
            SetWindowTextW(self.folder, wide(&folder).as_ptr());
            SetFocus(self.play);
        }
        true
    }

    /// Play.
    fn start(&self) {
        if self.read().game.as_os_str().is_empty() && !self.browse() {
            return;
        }
        let choices = self.read();
        match obstacle(&self.at, &choices) {
            Some((text, None)) => {
                say(self.handle, &text, MB_ICONWARNING);
                return;
            }
            Some((text, Some(page))) => {
                if say(self.handle, &text, MB_YESNO | MB_ICONWARNING) {
                    system::open(page);
                }
                return;
            }
            None => {}
        }
        if let Err(error) = self.at.make(&choices).and_then(|()| self.save()) {
            let text = format!(
                "BudgetVice cannot write to its own folder:\n{}\n\n{error}\n\nMove it to a folder of yours, such as \
                 C:\\Games.",
                self.at.root.display()
            );
            say(self.handle, &text, MB_ICONWARNING);
            return;
        }
        self.busy(true);
        self.stop.store(false, SeqCst);
        let preparing = Arc::new(Together::new());
        *self.preparing.borrow_mut() = preparing.clone();
        let (at, stop, card, window) = (
            self.at.clone(),
            self.stop.clone(),
            self.card.clone(),
            self.handle as isize,
        );
        std::thread::spawn(move || {
            let window = window as HWND;
            let program = at.program();
            let start = Start {
                at: &at,
                choices,
                card,
                stop: &stop,
                preparing: &preparing,
                tell: &|news| send(window, NEWS, news),
                ask: &|question| say(window, question, MB_YESNO | MB_ICONQUESTION),
                elevate: &|argument| system::as_administrator(window, &program, argument),
            };
            send(window, END, start.run());
        });
    }

    fn stop(&self) {
        if self.state.get() == State::Busy && !self.stop.swap(true, SeqCst) {
            self.preparing.borrow().end();
            // SAFETY: a call on our own window from its thread.
            unsafe { EnableWindow(self.play, 0) };
        }
    }

    /// Between Play and the title's window: only Stop can be pressed.
    fn busy(&self, busy: bool) {
        self.state
            .set(if busy { State::Busy } else { State::Ready });
        self.turned.set(Some(Instant::now()));
        // SAFETY: calls on our own windows from their thread.
        unsafe {
            SetWindowTextW(self.play, if busy { w!("Stop") } else { w!("Play") });
            EnableWindow(self.play, 1);
            SetFocus(self.play);
            for &control in self.lists.iter().chain([&self.folder, &self.browse]) {
                EnableWindow(control, i32::from(!busy));
            }
            ShowWindow(self.bar, if busy { SW_SHOWNA } else { SW_HIDE });
            InvalidateRect(self.play, null(), 0);
        }
        self.progress(None);
        self.explain("");
    }

    /// How much is done, or a bar that only says that something is.
    fn progress(&self, share: Option<(u64, u64)>) {
        // SAFETY: calls on our own window from its thread.
        unsafe {
            let style = GetWindowLongPtrW(self.bar, GWL_STYLE);
            let marquee = PBS_MARQUEE as isize;
            let wanted = if share.is_none() {
                style | marquee
            } else {
                style & !marquee
            };
            if wanted != style {
                SetWindowLongPtrW(self.bar, GWL_STYLE, wanted);
                SendMessageW(self.bar, PBM_SETMARQUEE, usize::from(share.is_none()), 0);
            }
            if let Some((done, all)) = share {
                SendMessageW(self.bar, PBM_SETRANGE32, 0, all as isize);
                SendMessageW(self.bar, PBM_SETPOS, done as usize, 0);
            }
        }
    }

    fn news(&self, news: News) {
        match news {
            News::Doing(text, share) if self.state.get() == State::Busy => {
                self.explain(&text);
                self.progress(share);
            }
            News::Doing(..) => {}
            News::DeclinedAdmin => {
                self.choices.borrow_mut().declined_admin = true;
                let _ = self.save();
            }
            News::Playing => {
                self.state.set(State::Playing);
                // SAFETY: a call on our own window from its thread.
                unsafe { ShowWindow(self.handle, SW_HIDE) };
            }
        }
    }

    fn ended(&self, end: End) {
        self.busy(false);
        if self.leave.get() || matches!(end, End::Quit) {
            // SAFETY: a call on our own window from its thread.
            unsafe { DestroyWindow(self.handle) };
            return;
        }
        // SAFETY: calls on our own window from its thread.
        unsafe {
            ShowWindow(self.handle, SW_SHOW);
            SetForegroundWindow(self.handle);
        }
        match end {
            End::Quit => {}
            End::Stopped => self.explain("Stopped. The shaders prepared so far are kept."),
            End::Failed(text, false) => {
                say(self.handle, &text, MB_ICONERROR);
            }
            End::Failed(text, true) => {
                let text =
                    format!("{text}\n\nThe files in the folder logs may tell more. Open it?");
                if say(self.handle, &text, MB_YESNO | MB_ICONERROR) {
                    system::open(self.at.logs());
                }
            }
        }
    }

    fn close(&self) {
        if self.state.get() == State::Busy {
            self.leave.set(true);
            return self.stop();
        }
        if self.state.get() == State::Ready {
            let _ = self.save();
        }
        // SAFETY: a call on our own window from its thread.
        unsafe { DestroyWindow(self.handle) };
    }

    fn paint(&self) {
        let mut paint = PAINTSTRUCT::default();
        // SAFETY: the usual pair; `paint` outlives both.
        unsafe {
            let to = BeginPaint(self.handle, &mut paint);
            let (w, h) = (self.px(WIDTH), self.px(HEAD));
            picture(to, w, h, &art::sunset(w, h));
            let [_, name, line, _] = self.fonts.get();
            let left = self.px(EDGE);
            write(
                to,
                name,
                "BudgetVice",
                RECT {
                    left,
                    top: self.px(16),
                    right: w,
                    bottom: self.px(56),
                },
                DT_LEFT,
            );
            let version = concat!(
                "For GTX 10 graphics cards  ·  version ",
                env!("CARGO_PKG_VERSION")
            );
            write(
                to,
                line,
                version,
                RECT {
                    left,
                    top: self.px(54),
                    right: w,
                    bottom: self.px(76),
                },
                DT_LEFT,
            );
            EndPaint(self.handle, &paint);
        }
    }

    fn draw_play(&self, item: &DRAWITEMSTRUCT) {
        let has = |state| item.itemState & state != 0;
        let mut place = item.rcItem;
        let (w, h) = (place.right - place.left, place.bottom - place.top);
        // SAFETY: a system colour, and drawing on what the button gave us.
        unsafe {
            let face = art::button(
                w,
                h,
                swap(GetSysColor(COLOR_WINDOW)),
                has(ODS_SELECTED),
                !has(ODS_DISABLED),
            );
            picture(item.hDC, w, h, &face);
            let text = if self.state.get() == State::Ready {
                "Play"
            } else {
                "Stop"
            };
            write(item.hDC, self.fonts.get()[3], text, place, DT_CENTER);
            if has(ODS_FOCUS) && !has(ODS_NOFOCUSRECT) {
                let gap = self.px(4);
                place = RECT {
                    left: gap,
                    top: gap,
                    right: w - gap,
                    bottom: h - gap,
                };
                DrawFocusRect(item.hDC, &place);
            }
        }
    }
}

/// Red and blue the other way round: Windows' colours and ours.
const fn swap(colour: u32) -> u32 {
    ((colour & 255) << 16) | (colour & 0xff00) | ((colour >> 16) & 255)
}

/// # Safety
/// `to` must be a device context to draw on.
unsafe fn picture(to: HDC, w: i32, h: i32, pixels: &[u32]) {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h, // the top row first
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(pixels.len(), (w * h) as usize);
    // SAFETY: `info` describes `pixels`, which outlive the call.
    unsafe {
        SetDIBitsToDevice(
            to,
            0,
            0,
            w as u32,
            h as u32,
            0,
            0,
            0,
            h as u32,
            pixels.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
        );
    }
}

/// White letters.
///
/// # Safety
/// `to` must be a device context to draw on, and `font` a font.
unsafe fn write(to: HDC, font: HFONT, text: &str, mut place: RECT, how: u32) {
    let text: Vec<u16> = text.encode_utf16().collect();
    let how = how | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
    // SAFETY: the text is as long as said; the old font goes back at the end.
    unsafe {
        let old = SelectObject(to, font);
        SetBkMode(to, TRANSPARENT as i32);
        SetTextColor(to, 0x00ff_ffff as COLORREF);
        DrawTextW(to, text.as_ptr(), text.len() as i32, &mut place, how);
        SelectObject(to, old);
    }
}

fn add(list: HWND, text: &str) {
    // SAFETY: the text ends with a zero and outlives the call.
    unsafe { SendMessageW(list, CB_ADDSTRING, 0, wide(text).as_ptr() as LPARAM) };
}

fn choose(list: HWND, line: usize) {
    // SAFETY: a plain message to a list of ours.
    unsafe { SendMessageW(list, CB_SETCURSEL, line, 0) };
}

/// Hands something to the window's thread.
fn send<T>(window: HWND, message: u32, what: T) {
    let what = Box::into_raw(Box::new(what));
    // SAFETY: the window's thread takes the box back; if there is none any
    // more, this one does.
    unsafe {
        if PostMessageW(window, message, 0, what as LPARAM) == 0 {
            drop(Box::from_raw(what));
        }
    }
}

unsafe extern "system" fn procedure(
    handle: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: the pointer is that of `open`'s window, or null before it is
    // set. Only this thread uses it, and only through a shared reference.
    let window = unsafe { (GetWindowLongPtrW(handle, GWLP_USERDATA) as *const Window).as_ref() };
    let Some(window) = window else {
        // SAFETY: what Windows gave us, handed on.
        return unsafe { DefWindowProcW(handle, message, wparam, lparam) };
    };
    match message {
        WM_PAINT => window.paint(),
        WM_DRAWITEM => {
            // SAFETY: Windows gives this message with such a structure.
            window.draw_play(unsafe { &*(lparam as *const DRAWITEMSTRUCT) });
            return 1;
        }
        WM_CTLCOLORSTATIC => {
            let colour = if lparam as HWND == window.hint {
                COLOR_GRAYTEXT
            } else {
                COLOR_WINDOWTEXT
            };
            // SAFETY: the device context is the control's, for this message.
            return unsafe {
                SetTextColor(wparam as HDC, GetSysColor(colour));
                SetBkColor(wparam as HDC, GetSysColor(COLOR_WINDOW));
                GetSysColorBrush(COLOR_WINDOW) as LRESULT
            };
        }
        WM_COMMAND => window.command(wparam & 0xffff, (wparam >> 16) as u32 & 0xffff),
        // Enter is Play, wherever the focus is.
        DM_GETDEFID => return (DC_HASDEFID << 16) | IDOK as isize,
        WM_ACTIVATE => {
            // The control that had the focus gets it back with the window.
            // SAFETY: calls on our own windows from their thread.
            unsafe {
                if wparam as u32 & 0xffff == WA_INACTIVE {
                    window.focus.set(GetFocus());
                } else if !window.focus.get().is_null() {
                    SetFocus(window.focus.get());
                }
            }
        }
        WM_DPICHANGED => {
            // SAFETY: Windows gives this message with the place it suggests.
            let to = unsafe { &*(lparam as *const RECT) };
            window.fit((wparam & 0xffff) as u32, Some((to.left, to.top)));
        }
        // SAFETY: `send` made both boxes, and each message comes once.
        NEWS => window.news(*unsafe { Box::from_raw(lparam as *mut News) }),
        // SAFETY: as above.
        END => window.ended(*unsafe { Box::from_raw(lparam as *mut End) }),
        WM_CLOSE => window.close(),
        // SAFETY: ends the loop in `open`.
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        // SAFETY: what Windows gave us, handed on.
        _ => return unsafe { DefWindowProcW(handle, message, wparam, lparam) },
    }
    0
}
